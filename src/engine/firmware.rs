//! Which firmware brought which generation of keys.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Firmware {
    pub generation: u8,
    pub version: (u8, u8, u8),
}

const fn firmware(generation: u8, major: u8, minor: u8, micro: u8) -> Firmware {
    Firmware { generation, version: (major, minor, micro) }
}

/// Generation 1 uses the keys and the firmware of generation 0, so it isn't listed.
pub const FIRMWARES: [Firmware; 20] = [
    firmware(0, 1, 0, 0),
    firmware(2, 3, 0, 0),
    firmware(3, 3, 0, 1),
    firmware(4, 4, 0, 0),
    firmware(5, 5, 0, 0),
    firmware(6, 6, 0, 0),
    firmware(7, 6, 2, 0),
    firmware(8, 7, 0, 0),
    firmware(9, 8, 1, 0),
    firmware(10, 9, 0, 0),
    firmware(11, 9, 1, 0),
    firmware(12, 12, 1, 0),
    firmware(13, 13, 0, 0),
    firmware(14, 14, 0, 0),
    firmware(15, 15, 0, 0),
    firmware(16, 16, 0, 0),
    firmware(17, 17, 0, 0),
    firmware(18, 18, 0, 0),
    firmware(19, 19, 0, 0),
    firmware(20, 20, 0, 0),
];

impl Firmware {
    pub fn of_generation(generation: u8) -> Option<Self> {
        FIRMWARES.into_iter().find(|f| f.generation == if generation == 1 { 0 } else { generation })
    }

    /// The form in which a cnmt states the system version that a title requires.
    pub fn system_version(self) -> u32 {
        let (major, minor, micro) = self.version;
        u32::from(major) << 26 | u32::from(minor) << 20 | u32::from(micro) << 16
    }
}

impl std::fmt::Display for Firmware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (major, minor, micro) = self.version;
        write!(f, "{major}.{minor}.{micro}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_their_encoding() {
        let nine_one = Firmware::of_generation(11).unwrap();
        assert_eq!(nine_one.to_string(), "9.1.0");
        assert_eq!(nine_one.system_version(), 0x2410_0000);
        assert_eq!(Firmware::of_generation(1).unwrap().generation, 0);
        assert_eq!(Firmware::of_generation(21), None);
        assert!(FIRMWARES.is_sorted_by_key(|f| (f.generation, f.system_version())));
    }
}
