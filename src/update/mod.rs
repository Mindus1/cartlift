//! Looks for a newer version of Cartlift and puts it in the place of this one. It doesn't know the window.

mod install;
mod list;
#[cfg(test)]
pub(crate) mod server;
mod source;

pub use install::{install, program, remove_old};
pub use list::{Package, read};
pub use source::Source;

use crate::engine::error::Error;

/// The order of the fields is the order of versions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version {
    numbers: [u32; 3],
    /// A release comes after all of its betas.
    beta: u32,
}

const RELEASE: u32 = u32::MAX;

impl Version {
    /// Reads `1.2.3` and `1.2.3-beta.4`, and nothing else.
    pub fn parse(text: &str) -> Option<Self> {
        // `parse` alone would also take `+1`.
        let number = |text: &str| text.parse::<u32>().ok().filter(|_| text.bytes().all(|byte| byte.is_ascii_digit()));
        let (numbers, beta) = match text.split_once('-') {
            Some((numbers, beta)) => (numbers, number(beta.strip_prefix("beta.")?)?),
            None => (text, RELEASE),
        };
        let numbers: Vec<u32> = numbers.split('.').map(number).collect::<Option<_>>()?;
        Some(Self { numbers: numbers.try_into().ok()?, beta })
    }

    /// The one that is running.
    pub fn own() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("Cargo.toml has a version")
    }

    pub fn is_beta(self) -> bool {
        self.beta != RELEASE
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [major, minor, patch] = self.numbers;
        write!(f, "{major}.{minor}.{patch}")?;
        if self.is_beta() { write!(f, "-beta.{}", self.beta) } else { Ok(()) }
    }
}

/// Why there is no update.
#[derive(Debug)]
pub enum Trouble {
    /// GitHub doesn't answer.
    Offline,
    /// It isn't signed by us, isn't complete or makes no sense.
    Untrusted,
    /// The folder of the program can't be written to.
    NoAccess,
    /// The new version doesn't run on this computer.
    DoesNotStart,
    Cancelled,
    Failed(Error),
}

impl From<Error> for Trouble {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

impl From<std::io::Error> for Trouble {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_their_numbers() {
        let v = |text| Version::parse(text).unwrap();
        assert!(v("0.1.10") > v("0.1.9") && v("0.2.0") > v("0.1.10") && v("1.0.0") > v("0.9.9"));
        assert!(v("0.1.2") > v("0.1.2-beta.10") && v("0.1.2-beta.10") > v("0.1.2-beta.2") && v("0.1.2-beta.1") > v("0.1.1"));
        assert!(v("0.1.2-beta.1").is_beta() && !v("0.1.2").is_beta());
        for text in ["0.1.2", "10.20.30-beta.4"] {
            assert_eq!(v(text).to_string(), text);
        }
        let useless =
            ["", "1", "1.2", "1.2.3.4", "v1.2.3", "1.2.x", "1.2.-3", "1.+2.3", "1.2.3-", "1.2.3-rc.1", "1.2.3-beta", "99999999999.0.0"];
        for text in useless {
            assert!(Version::parse(text).is_none(), "{text}");
        }
    }
}
