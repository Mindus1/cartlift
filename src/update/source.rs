//! Fetching the list and the packages.

use super::list::LARGEST_LIST;
use super::{Package, Trouble, Version, read};
use crate::engine::keys::from_hex;
use crate::engine::output::NewFile;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const PATIENCE_FOR_THE_LIST: Duration = Duration::from_secs(15);
const PATIENCE_FOR_A_PACKAGE: Duration = Duration::from_secs(15 * 60);

/// The name of this system in the list. Whoever builds Cartlift for another one gets no updates.
const SYSTEM: &str = match () {
    () if cfg!(all(windows, target_arch = "x86_64")) => "windows-x64",
    () if cfg!(all(target_os = "linux", target_arch = "x86_64")) => "linux-x64",
    () => "other",
};

/// Where updates come from, and who has to have signed them.
#[derive(Clone)]
pub struct Source {
    list: String,
    /// Packages are below it, in a folder for each version.
    packages: String,
    /// Without one nothing is believed.
    key: Option<[u8; 32]>,
}

impl Source {
    pub fn github() -> Self {
        let list = if Version::own().is_beta() {
            "https://raw.githubusercontent.com/ferrichrome/cartlift/updates/beta/update.txt"
        } else {
            "https://github.com/ferrichrome/cartlift/releases/latest/download/update.txt"
        };
        Self {
            list: list.into(),
            packages: "https://github.com/ferrichrome/cartlift/releases/download".into(),
            key: from_hex(include_str!("../../assets/update-key.txt").trim()),
        }
    }

    /// Another place with a key of its own, for trying it out.
    #[cfg(any(test, feature = "driver"))]
    pub fn at(address: &str, key: [u8; 32]) -> Self {
        Self { list: format!("{address}/update.txt"), packages: address.into(), key: Some(key) }
    }

    /// What there is for this system, whether it is newer or not.
    pub fn newest(&self) -> Result<Option<Package>, Trouble> {
        let mut list = Vec::new();
        // One byte more than allowed shows that it is too long.
        self.get(&self.list, PATIENCE_FOR_THE_LIST)?.take(LARGEST_LIST + 1).read_to_end(&mut list).map_err(|_| Trouble::Offline)?;
        read(&list, self.key.as_ref().ok_or(Trouble::Untrusted)?, SYSTEM)
    }

    /// Fetches a package into `folder`. It only gets its name if it is what was signed.
    /// `progress` says whether to go on.
    pub fn fetch(&self, package: &Package, folder: &Path, progress: &(dyn Fn(f32) -> bool + Sync)) -> Result<PathBuf, Trouble> {
        let url = format!("{}/v{}/{}", self.packages, package.version, package.name);
        let mut answer = self.get(&url, PATIENCE_FOR_A_PACKAGE)?.take(package.size + 1);
        let target = folder.join(&package.name);
        let mut file = NewFile::create(&target)?;
        let (mut hasher, mut done, mut buffer) = (Sha256::new(), 0, vec![0; 64 << 10]);
        loop {
            let length = answer.read(&mut buffer).map_err(|_| Trouble::Offline)?;
            if length == 0 {
                break;
            }
            done += length as u64;
            hasher.update(&buffer[..length]);
            file.write_all(&buffer[..length])?;
            if !progress((done as f32 / package.size as f32).min(1.0)) {
                return Err(Trouble::Cancelled);
            }
        }
        if done != package.size || <[u8; 32]>::from(hasher.finalize()) != package.sha256 {
            return Err(Trouble::Untrusted);
        }
        file.finish()?;
        Ok(target)
    }

    fn get(&self, url: &str, patience: Duration) -> Result<impl Read + use<>, Trouble> {
        let config = ureq::Agent::config_builder()
            // Also for wherever it is sent on to.
            .https_only(url.starts_with("https://"))
            // Without a version, because nobody has to know which one somebody uses.
            .user_agent("Cartlift")
            .timeout_global(Some(patience))
            .tls_config(ureq::tls::TlsConfig::builder().root_certs(trusted()).build())
            .build();
        let answer = ureq::Agent::new_with_config(config).get(url).call().map_err(|_| Trouble::Offline)?;
        Ok(answer.into_body().into_reader())
    }
}

/// Virus scanners and companies that look into HTTPS add their own authority to Windows. What is fetched has our
/// signature anyway. Linux has no such place that every distribution agrees on.
fn trusted() -> ureq::tls::RootCerts {
    if cfg!(windows) { ureq::tls::RootCerts::PlatformVerifier } else { ureq::tls::RootCerts::WebPki }
}

#[cfg(test)]
mod tests {
    use super::super::server::{Answer, Server, Signer};
    use super::*;
    use crate::engine::fixture;

    fn package(content: &[u8]) -> Package {
        Package {
            version: Version::parse("9.0.0").unwrap(),
            name: "Cartlift-x".into(),
            size: content.len() as u64,
            sha256: Sha256::digest(content).into(),
        }
    }

    type Files = Vec<(String, Vec<u8>)>;

    /// Fetches what the server has where a package with the content `signed` should be.
    fn fetch(name: &str, signed: &[u8], answer: Answer) -> (Result<PathBuf, Trouble>, Files) {
        let (folder, server) = (fixture::folder(name), Server::start());
        server.put("/v9.0.0/Cartlift-x", answer);
        let result = Source::at(&server.address, [0; 32]).fetch(&package(signed), &folder, &|_| true);
        (result, folder.files())
    }

    #[test]
    fn a_package_arrives_as_it_was_signed() {
        let content: Vec<u8> = (0..300_000u32).map(|i| i as u8).collect();
        let (result, files) = fetch("fetch", &content, Answer::File(content.clone()));
        assert!(result.unwrap().ends_with("Cartlift-x"));
        assert_eq!(files, [("Cartlift-x".into(), content)]);
    }

    #[test]
    fn a_package_that_is_anything_else_is_gone() {
        let wrong = [("changed", &b"abcX"[..]), ("short", b"abc"), ("long", b"abcde"), ("empty", b"")];
        for (name, content) in wrong {
            let (result, files) = fetch(name, b"abcd", Answer::File(content.into()));
            assert!(matches!(result, Err(Trouble::Untrusted)), "{name}: {result:?}");
            assert!(files.is_empty(), "{name}");
        }
        let (result, files) = fetch("endless", &[7; 10_000], Answer::Endless);
        assert!(matches!(result, Err(Trouble::Untrusted)) && files.is_empty());
    }

    #[test]
    fn progress_ends_with_the_package() {
        let (folder, server) = (fixture::folder("progress"), Server::start());
        server.put("/v9.0.0/Cartlift-x", Answer::File(vec![1; 500_000]));
        let seen = std::sync::Mutex::new(Vec::new());
        Source::at(&server.address, [0; 32])
            .fetch(&package(&[1; 500_000]), &folder, &|part| {
                seen.lock().unwrap().push(part);
                true
            })
            .unwrap();
        let seen = seen.into_inner().unwrap();
        assert!(seen.is_sorted() && seen.len() > 1 && seen.last() == Some(&1.0));
    }

    #[test]
    fn the_list_is_read_or_the_reason_told() {
        let (server, signer) = (Server::start(), Signer::new());
        let source = Source::at(&server.address, signer.key());
        assert!(matches!(source.newest(), Err(Trouble::Offline)), "there is no list yet");
        server.put("/update.txt", Answer::File(b"<!DOCTYPE html>\n<h1>Hotel WiFi</h1>".into()));
        assert!(matches!(source.newest(), Err(Trouble::Untrusted)));
        server.put("/update.txt", Answer::Endless);
        assert!(matches!(source.newest(), Err(Trouble::Untrusted)));
        let hash = "00".repeat(32);
        let json = format!(r#"{{"version":"9.0.0","files":{{"{SYSTEM}":{{"name":"Cartlift-x","size":1,"sha256":"{hash}"}}}}}}"#);
        server.put("/update.txt", Answer::File(signer.sign(&json)));
        assert_eq!(source.newest().unwrap().unwrap().version.to_string(), "9.0.0");
        assert!(matches!(Source { key: None, ..source }.newest(), Err(Trouble::Untrusted)));
        let nobody = Source::at("http://127.0.0.1:9", signer.key());
        assert!(matches!(nobody.newest(), Err(Trouble::Offline)));
    }

    #[test]
    fn github_is_only_asked_through_https() {
        let source = Source::github();
        assert!(source.list.starts_with("https://") && source.packages.starts_with("https://"));
    }

    #[test]
    fn a_download_can_be_cancelled() {
        let (folder, server) = (fixture::folder("cancel-fetch"), Server::start());
        server.put("/v9.0.0/Cartlift-x", Answer::File(vec![1; 500_000]));
        let result = Source::at(&server.address, [0; 32]).fetch(&package(&[1; 500_000]), &folder, &|part| part < 0.2);
        assert!(matches!(result, Err(Trouble::Cancelled)) && folder.names().is_empty());
    }

    #[test]
    #[ignore = "needs the internet"]
    fn github_answers() {
        let mut page = String::new();
        let url = "https://github.com/ferrichrome/cartlift/releases/download/v0.1.1/SHA256SUMS";
        Source::github().get(url, PATIENCE_FOR_THE_LIST).unwrap().read_to_string(&mut page).unwrap();
        assert!(page.contains("Cartlift-v0.1.1-windows-x64.zip"));
    }
}
