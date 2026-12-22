//! The few facts that are needed from `main.npdm`, which describes a program.

use super::nca::{u32_at, u64_at};

const ACI0_OFFSET: usize = 0x70;
const ACID_OFFSET: usize = 0x78;

pub fn title_id(npdm: &[u8]) -> Option<u64> {
    let aci0 = part(npdm, ACI0_OFFSET)?;
    (aci0.len() >= 0x18 && &aci0[..4] == b"ACI0").then(|| u64_at(aci0, 0x10))
}

/// Its signature is longer, so the part that is signed begins later.
pub fn is_for_switch_2(npdm: &[u8]) -> bool {
    part(npdm, ACID_OFFSET).and_then(|acid| acid.get(0x300..0x304)) == Some(b"ACID")
}

fn part(npdm: &[u8], offset_at: usize) -> Option<&[u8]> {
    if npdm.len() < 0x80 || &npdm[..4] != b"META" {
        return None;
    }
    npdm.get(u32_at(npdm, offset_at) as usize..)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;
    use nxformat_packer::import::{structures::NpdmProfile, synthetic};

    #[test]
    fn id_and_console() {
        let npdm = fixture::npdm(fixture::GAME);
        assert_eq!(title_id(&npdm), Some(fixture::GAME));
        assert!(!is_for_switch_2(&npdm));
        assert!(is_for_switch_2(&synthetic::npdm(1, NpdmProfile::MetaAcid3072V1)));
        assert_eq!(title_id(&npdm[..0x90]), None);
        assert_eq!(title_id(b"META"), None);
    }
}
