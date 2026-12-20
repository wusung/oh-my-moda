use super::*;

fn git(spec: &str) -> GitSource {
    classify(spec, false).expect("應可解析").expect("應判為 git 位址")
}

fn err(spec: &str) -> String {
    classify(spec, false).expect_err("應拒絕")
}

#[test]
fn ssh_address_with_and_without_dot_git() {
    let g = git("git@github.com:owner/repo.git");
    assert_eq!((g.host.as_str(), g.owner.as_str(), g.repo.as_str()), ("github.com", "owner", "repo"));
    assert_eq!(g.clone_url, "git@github.com:owner/repo.git");
    assert_eq!(git("git@gitlab.example.com:org/my-plugin").repo, "my-plugin");
}

#[test]
fn https_address_normalizes_clone_url() {
    let g = git("https://github.com/owner/repo");
    assert_eq!(g.clone_url, "https://github.com/owner/repo.git");
    assert_eq!(g.address, "https://github.com/owner/repo");
    assert_eq!(git("https://git.example.com:8443/o/r.git/").clone_url, "https://git.example.com:8443/o/r.git");
}

#[test]
fn shorthand_maps_to_github() {
    let g = git("owner/repo");
    assert_eq!(g.clone_url, "https://github.com/owner/repo.git");
    assert_eq!((g.owner.as_str(), g.repo.as_str()), ("owner", "repo"));
}

#[test]
fn existing_sources_are_not_git() {
    assert_eq!(classify("owner/repo", true), Ok(None));
    assert_eq!(classify("https://example.com/p/plugin.zip", false), Ok(None));
    assert_eq!(classify("https://example.com/a/b/c", false), Ok(None));
    assert_eq!(classify("http://example.com/o/r", false), Ok(None));
    assert_eq!(classify("my-plugin@market", false), Ok(None));
}

#[test]
fn malformed_addresses_rejected_with_examples() {
    for spec in ["git@github.com", "git@:o/r", "git@h:o/r/x", "a/b/c", "owner /repo", "ssh://h/o/r", "o/..", "https://h/a/b/c.git"] {
        let e = err(spec);
        assert!(e.contains(FORMAT_EXAMPLES), "{spec}: {e}");
    }
}

#[test]
fn credentials_in_https_not_echoed() {
    let e = err("https://user:s3cret@github.com/o/r.git");
    assert!(!e.contains("s3cret"), "{e}");
}
