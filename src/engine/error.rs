//! What can go wrong, as values. The window turns them into sentences.

use std::borrow::Cow;
use std::io;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug)]
pub enum Error {
    Cancelled,
    DiskFull,
    /// The operating system refused something.
    Io(io::Error),
    /// The content contradicts itself. The detail is for developers and isn't shown.
    Damaged(Cow<'static, str>),
    /// Neither the content nor the name says that this is a package.
    UnknownFile,
    /// Valid, but nothing this program can read.
    Unsupported(Cow<'static, str>),
    /// The name of the key, never its value.
    MissingKey(String),
    /// The header of an NCA is nonsense after decryption: a wrong `header_key` or a broken file.
    Unreadable,
    /// `prod.keys` isn't one.
    BadKeyFile,
    /// A package needs keys and there is no `prod.keys` that works.
    NoKeys,
    /// There is nothing in the input that could be worked on.
    NothingInside,
    /// The job ended without a single result.
    NothingWritten,
    /// An update that needs the game it belongs to.
    GameMissing,
    /// An NCA that the package lists but doesn't contain.
    PartMissing(String),
    /// Several programs in one game; only the first has a place in the output.
    MorePrograms,
    /// A name from a package that can't be a file on Windows.
    UnsafeName(String),
    /// Two names that differ only in case.
    SameName(String),
    /// The result would be inside the folder that is packed.
    OutputInsideInput,
    /// Bytes that are needed at least, and bytes that are free.
    NotEnoughSpace {
        needed: u64,
        free: u64,
    },
    /// `exefs/main.npdm` is missing, so nobody knows which game this is.
    TitleIdMissing,
    /// A folder with an update or a DLC whose name isn't a version.
    NoVersion(String),
    /// Extracting would replace one of the files that are extracted.
    IsInput,
    /// The folder for the results can't be made or used.
    OutputFolder {
        path: String,
        reason: Box<Error>,
    },
    /// Only NSP, NSZ, XCI and XCZ make sense here.
    PackagesOnly,
    /// The input isn't one that this target can be made from.
    WrongInput,
    /// The message of nxformat, in its own words.
    Nxformat(String),
    /// A bug.
    Internal,
}

impl Error {
    pub fn damaged(detail: impl Into<Cow<'static, str>>) -> Self {
        Error::Damaged(detail.into())
    }

    /// Errors after which it makes no sense to go on with other parts.
    pub fn stops_the_job(&self) -> bool {
        matches!(self, Error::Cancelled | Error::DiskFull)
    }
}

const ERROR_HANDLE_DISK_FULL: i32 = 39;
const ERROR_DISK_FULL: i32 = 112;

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        // Other systems use these numbers for something else.
        let is_full = cfg!(windows) && matches!(error.raw_os_error(), Some(ERROR_HANDLE_DISK_FULL | ERROR_DISK_FULL));
        if is_full || matches!(error.kind(), io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded) {
            return Error::DiskFull;
        }
        // Reads and decoders have no other way to pass our own errors through `std::io`.
        match error.downcast::<Carried>() {
            Ok(carried) => carried.0,
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Error::damaged("ends too early"),
            // Without a number it doesn't come from the system but from a decoder that didn't like the data.
            Err(error) if error.raw_os_error().is_none() => Error::Damaged(error.to_string().into()),
            Err(error) => Error::Io(error),
        }
    }
}

impl From<Error> for io::Error {
    fn from(error: Error) -> Self {
        match error {
            Error::Io(error) => error,
            other => io::Error::other(Carried(other)),
        }
    }
}

#[derive(Debug)]
struct Carried(Error);

impl std::fmt::Display for Carried {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl std::error::Error for Carried {}

impl From<libhac::Error> for Error {
    fn from(error: libhac::Error) -> Self {
        match error {
            libhac::Error::Io(error) => error.into(),
            libhac::Error::Unsupported(detail) => Error::Unsupported(detail.into()),
            libhac::Error::MissingKey(name) | libhac::Error::MissingTitleKey(name) => Error::MissingKey(name),
            other => Error::Damaged(other.to_string().into()),
        }
    }
}

impl From<Error> for libhac::Error {
    fn from(error: Error) -> Self {
        libhac::Error::Io(error.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_is_recognized() {
        let is_full = |number| matches!(Error::from(io::Error::from_raw_os_error(number)), Error::DiskFull);
        assert!(matches!(Error::from(io::Error::from(io::ErrorKind::StorageFull)), Error::DiskFull));
        assert!(!is_full(5));
        // The same numbers mean something else on other systems: 39 is a folder that isn't empty on Linux.
        assert_eq!([is_full(112), is_full(39)], [cfg!(windows); 2]);
        assert_eq!(is_full(28), cfg!(unix));
    }

    #[test]
    fn what_a_decoder_says_is_damage() {
        let error = zstd::decode_all(&b"no zstd stream"[..]).unwrap_err();
        assert!(matches!(Error::from(error), Error::Damaged(_)));
    }

    #[test]
    fn own_errors_survive_the_way_through_the_libraries() {
        let through_io = Error::from(io::Error::from(Error::Cancelled));
        assert!(matches!(through_io, Error::Cancelled));
        let through_libhac = Error::from(libhac::Error::from(Error::MissingKey("titlekek_05".into())));
        assert!(matches!(through_libhac, Error::MissingKey(name) if name == "titlekek_05"));
    }
}
