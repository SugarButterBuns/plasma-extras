//! Which version of this app is the newest.
//!
//! The project's `newest-release` file names it, so an up-to-date app has nothing more to
//! download. Its checksum is kept there, apart from the release it has to match.

pub const RELEASE_FILE: &str = "plasma-extras-rust/newest-release";

type Version = [u32; 3];

#[derive(Debug, PartialEq, Eq)]
pub struct Release {
    version: Version,
    pub sha256: String,
}

impl Release {
    /// Reads a line like `2.0.0 <sha256>`. `None` if it's anything else.
    pub fn parse(line: &str) -> Option<Self> {
        let (version, sha256) = line.trim().split_once(' ')?;
        let is_hash = sha256.len() == 64 && sha256.bytes().all(|byte| byte.is_ascii_hexdigit());
        Some(Self {
            version: parse_version(version)?,
            sha256: is_hash.then(|| sha256.to_ascii_lowercase())?,
        })
    }

    pub fn is_newer_than(&self, version: &str) -> bool {
        parse_version(version).is_some_and(|version| self.version > version)
    }

    pub fn version(&self) -> String {
        self.version.map(|part| part.to_string()).join(".")
    }

    pub fn url(&self) -> String {
        let version = self.version();
        format!(
            "https://github.com/SugarButterBuns/plasma-extras/releases/download/v{version}/plasma-extras"
        )
    }
}

fn parse_version(version: &str) -> Option<Version> {
    let parts: Option<Vec<u32>> = version.split('.').map(|part| part.parse().ok()).collect();
    parts?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        let hash = "a".repeat(64);
        let release = Release::parse(&format!("2.10.0 {hash}\n")).unwrap();
        assert!(release.is_newer_than("2.9.9"));
        assert!(!release.is_newer_than("2.10.0"));
        assert!(!release.is_newer_than("3.0.0"));
        assert!(release.is_newer_than(env!("CARGO_PKG_VERSION")));
        assert!(release.url().ends_with("/v2.10.0/plasma-extras"));
    }

    #[test]
    fn refuses_anything_unexpected() {
        let hash = "a".repeat(64);
        for line in [
            String::new(),
            "2.0.0".into(),
            "2.0.0 abc".into(),
            format!("2.0 {hash}"),
            format!("2.0.0/../../x {hash}"),
            format!("2.0.0 {}", "z".repeat(64)),
            format!("2.0.0 {hash} more"),
        ] {
            assert_eq!(Release::parse(&line), None, "{line}");
        }
    }
}
