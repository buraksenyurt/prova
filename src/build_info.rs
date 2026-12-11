//! Which build of Prova is running: the crate version and, when CI sets
//! `PROVA_COMMIT` at build time, the commit it was built from. Shown in the
//! page footer so a bug report can name the exact build.

/// From Cargo.toml; the release workflow requires the tag to match it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Full commit id set by CI (`PROVA_COMMIT`); absent in local builds.
const COMMIT: Option<&str> = option_env!("PROVA_COMMIT");

/// The first seven characters of a commit id, if it looks like one.
pub fn short_commit(id: &str) -> Option<&str> {
    let id = id.trim();
    (id.len() >= 7 && id.chars().all(|c| c.is_ascii_hexdigit())).then(|| &id[..7])
}

pub fn commit() -> Option<&'static str> {
    COMMIT.map(str::trim).filter(|c| short_commit(c).is_some())
}

pub fn release_url() -> String {
    format!("{REPOSITORY}/releases/tag/v{VERSION}")
}

pub fn commit_url(id: &str) -> String {
    format!("{REPOSITORY}/commit/{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_commit_takes_seven_hex_chars() {
        assert_eq!(short_commit("4754da1c0ffee"), Some("4754da1"));
        assert_eq!(short_commit(" 4754da1 \n"), Some("4754da1"));
        assert_eq!(short_commit("4754da"), None);
        assert_eq!(short_commit("not-a-commit"), None);
        assert_eq!(short_commit(""), None);
    }

    #[test]
    fn links_point_at_the_repository() {
        assert!(REPOSITORY.starts_with("https://github.com/"));
        assert_eq!(
            release_url(),
            format!("{REPOSITORY}/releases/tag/v{VERSION}")
        );
        assert_eq!(commit_url("abc"), format!("{REPOSITORY}/commit/abc"));
    }
}
