//! Bucket trees: sorted tables that say where each range of a section comes from.

use super::super::error::{Error, Result};
use super::header::{u32_at, u64_at};
use super::section::Table;
use libhac::ReadAt;
use std::ops::Range;

const NODE_SIZE: usize = 0x4000;
const NODE_HEADER: usize = 0x10;
const OFFSETS_PER_NODE: usize = (NODE_SIZE - NODE_HEADER) / 8;
/// Far more than the largest games have.
const LARGEST_TABLE: u64 = 512 << 20;

/// An entry of a table without its offset, which all of them start with.
pub trait Entry: Sized {
    const SIZE: usize;
    fn parse(raw: &[u8]) -> Self;
}

/// Ranges without gaps from 0 to `end`, each with its entry.
pub struct Ranges<E> {
    starts: Vec<u64>,
    entries: Vec<E>,
    end: u64,
}

/// The part of a read that lies in one range.
pub struct Piece<'a, E> {
    pub entry: &'a E,
    /// Of the range that the entry is for.
    pub range: Range<u64>,
    /// Counted from the start of the range.
    pub offset: u64,
    /// Which part of the buffer it fills.
    pub part: Range<usize>,
}

impl<E: Entry> Ranges<E> {
    pub fn read(source: &dyn ReadAt, table: &Table) -> Result<Self> {
        if table.size > LARGEST_TABLE {
            return Err(Error::damaged("table size"));
        }
        let count = table.entry_count as usize;
        let per_node = (NODE_SIZE - NODE_HEADER) / E::SIZE;
        let entry_nodes = count.div_ceil(per_node);
        let first = offset_nodes(entry_nodes) * NODE_SIZE;
        if count == 0 || first + entry_nodes * NODE_SIZE > table.size as usize {
            return Err(Error::damaged("table doesn't hold its entries"));
        }
        let raw = source.read_vec(table.offset, table.size as usize)?;
        let mut ranges = Self { starts: Vec::with_capacity(count), entries: Vec::with_capacity(count), end: 0 };
        for node in raw[first..].as_chunks::<NODE_SIZE>().0.iter().take(entry_nodes) {
            ranges.add_node(node, per_node)?;
        }
        if ranges.starts.len() != count || ranges.starts[0] != 0 {
            return Err(Error::damaged("table entries"));
        }
        Ok(ranges)
    }

    fn add_node(&mut self, node: &[u8], per_node: usize) -> Result<()> {
        let count = u32_at(node, 4) as usize;
        if count == 0 || count > per_node {
            return Err(Error::damaged("table node"));
        }
        for raw in node[NODE_HEADER..].chunks_exact(E::SIZE).take(count) {
            let start = u64_at(raw, 0);
            // The end of a node is where the next one begins, and the end of a table before its last node is no end.
            if self.starts.last().is_some_and(|last| *last >= start) || start < self.end {
                return Err(Error::damaged("table order"));
            }
            self.starts.push(start);
            self.entries.push(E::parse(raw));
        }
        self.end = u64_at(node, 8);
        if self.starts.last().is_some_and(|last| *last >= self.end) {
            return Err(Error::damaged("table end"));
        }
        Ok(())
    }
}

impl<E> Ranges<E> {
    pub fn end(&self) -> u64 {
        self.end
    }

    /// Calls `each` for every range that `length` bytes at `offset` touch.
    pub fn split(&self, offset: u64, length: usize, mut each: impl FnMut(Piece<E>) -> Result<()>) -> Result<()> {
        if offset.checked_add(length as u64).is_none_or(|end| end > self.end) {
            return Err(Error::damaged("read behind the last range"));
        }
        let mut done = 0;
        let mut index = self.starts.partition_point(|start| *start <= offset).saturating_sub(1);
        while done < length {
            let start = self.starts[index];
            let end = self.starts.get(index + 1).copied().unwrap_or(self.end);
            let at = offset + done as u64;
            let part = (end - at).min((length - done) as u64) as usize;
            each(Piece { entry: &self.entries[index], range: start..end, offset: at - start, part: done..done + part })?;
            done += part;
            index += 1;
        }
        Ok(())
    }
}

/// Nodes that only list offsets come before those with entries. One is enough until it can't list all
/// entry nodes. Then a second level follows, and what the first one has left over is used for it, too.
fn offset_nodes(entry_nodes: usize) -> usize {
    if entry_nodes <= OFFSETS_PER_NODE {
        return 1;
    }
    let second_level = entry_nodes.div_ceil(OFFSETS_PER_NODE);
    let left_over = OFFSETS_PER_NODE.saturating_sub(second_level.saturating_sub(1));
    1 + entry_nodes.saturating_sub(left_over).div_ceil(OFFSETS_PER_NODE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;

    struct Number(u32);
    impl Entry for Number {
        const SIZE: usize = 0x10;
        fn parse(raw: &[u8]) -> Self {
            Number(u32_at(raw, 8))
        }
    }

    fn tree(starts: &[u64], end: u64) -> (Vec<u8>, Table) {
        let entries: Vec<Vec<u8>> =
            starts.iter().enumerate().map(|(i, start)| [&start.to_le_bytes()[..], &(i as u64).to_le_bytes()].concat()).collect();
        let raw = fixture::bucket_tree(&entries, end);
        let table = Table { offset: 0, size: raw.len() as u64, entry_count: starts.len() as u32 };
        (raw, table)
    }

    fn pieces(ranges: &Ranges<Number>, offset: u64, length: usize) -> Vec<(u32, u64, usize)> {
        let mut out = Vec::new();
        ranges
            .split(offset, length, |piece| {
                out.push((piece.entry.0, piece.offset, piece.part.len()));
                Ok(())
            })
            .unwrap();
        out
    }

    #[test]
    fn a_read_is_split_at_the_borders() {
        let (raw, table) = tree(&[0, 10, 30], 50);
        let ranges = Ranges::<Number>::read(&raw, &table).unwrap();
        assert_eq!(pieces(&ranges, 5, 30), [(0, 5, 5), (1, 0, 20), (2, 0, 5)]);
        assert_eq!(pieces(&ranges, 10, 1), [(1, 0, 1)]);
        assert_eq!(pieces(&ranges, 50, 0), []);
        assert!(ranges.split(45, 6, |_| Ok(())).is_err());
        assert!(ranges.split(u64::MAX, 6, |_| Ok(())).is_err());
    }

    #[test]
    fn many_entries_take_several_nodes_and_levels() {
        for count in [1023, 1024, 3000, 0x7FE * 1023 + 5] {
            let starts: Vec<u64> = (0..count).map(|i| i * 4).collect();
            let (raw, table) = tree(&starts, count * 4);
            let ranges = Ranges::<Number>::read(&raw, &table).unwrap();
            assert_eq!(ranges.end(), count * 4);
            assert_eq!(pieces(&ranges, count * 4 - 6, 6), [(count as u32 - 2, 2, 2), (count as u32 - 1, 0, 4)]);
        }
    }

    #[test]
    fn broken_tables_are_refused() {
        for (starts, end) in [(&[0u64, 10, 10][..], 50), (&[0, 30, 10], 50), (&[5, 10], 50), (&[0, 60], 50)] {
            let (raw, table) = tree(starts, end);
            assert!(Ranges::<Number>::read(&raw, &table).is_err(), "{starts:?}");
        }
        let (raw, table) = tree(&[0, 10], 50);
        for entry_count in [0, 1, 3, u32::MAX] {
            let table = Table { entry_count, ..table.clone() };
            assert!(Ranges::<Number>::read(&raw, &table).is_err(), "{entry_count}");
        }
        let huge = Table { size: u64::MAX, ..table.clone() };
        assert!(Ranges::<Number>::read(&raw, &huge).is_err());
        assert!(Ranges::<Number>::read(&raw[..0x5000].to_vec(), &table).is_err());
    }
}
