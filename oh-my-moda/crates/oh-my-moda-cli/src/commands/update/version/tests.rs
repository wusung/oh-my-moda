use super::*;

fn lt(a: &str, b: &str) -> bool {
    version_lt(a, b).unwrap()
}

#[test]
fn release_versions_compare_numerically() {
    for (a, b) in [("1.0.0", "1.0.1"), ("1.0.0", "1.1.0"), ("1.0.0", "2.0.0"), ("1.0.2", "1.0.10")] {
        assert!(lt(a, b), "{a} < {b}");
        assert!(!lt(b, a), "!({b} < {a})");
    }
    assert!(!lt("1.0.0", "1.0.0"));
}

#[test]
fn release_candidate_updates_to_release_and_newer_candidates() {
    for newer in ["0.8.0", "0.8.1", "0.8.0-rc.17"] {
        assert!(lt("0.8.0-rc.16", newer), "0.8.0-rc.16 < {newer}");
        assert!(!lt(newer, "0.8.0-rc.16"), "!({newer} < 0.8.0-rc.16)");
    }
    assert!(!lt("0.8.0-rc.16", "0.8.0-rc.16"));
    assert!(lt("0.8.0-rc.9", "0.8.0-rc.10"));
    assert!(!lt("0.8.0-rc.10", "0.8.0-rc.9"));
}

/// SemVer 2.0.0 §11 的範例順序。
#[test]
fn prerelease_precedence_follows_spec_example() {
    let order = [
        "1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta",
        "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0",
    ];
    for (i, a) in order.iter().enumerate() {
        for (j, b) in order.iter().enumerate() {
            assert_eq!(lt(a, b), i < j, "{a} < {b}");
        }
    }
}

#[test]
fn build_metadata_is_ignored() {
    assert!(!lt("1.0.0+1", "1.0.0+2"));
    assert!(!lt("1.0.0", "1.0.0+build-7"));
    assert!(lt("1.0.0-rc.1+z", "1.0.0+a"));
}

#[test]
fn single_leading_v_is_accepted() {
    assert!(lt("0.8.0-rc.16", "v0.8.0"));
    assert!(lt("v0.8.0", "0.8.1"));
    assert!(!lt("v0.8.0", "0.8.0"));
}

#[test]
fn numbers_beyond_u64_are_compared() {
    assert!(lt("1.0.18446744073709551615", "1.0.18446744073709551616"));
}

#[test]
fn invalid_versions_are_errors() {
    for bad in ["", "abc", "vv1.0.0", "V1.0.0", "v", "1.0", "1.0.0.0", "1.0.x", "01.0.0", "1.0.0-", "1.0.0-rc..1", "1.0.0-01", "1.0.0+", "1.0.0-rc_1", " 1.0.0"] {
        assert!(version_lt("1.0.0", bad).is_err(), "{bad:?}");
        assert!(version_lt(bad, "1.0.0").unwrap_err().contains(bad), "{bad:?}");
    }
}
