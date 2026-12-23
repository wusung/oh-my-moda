use super::*;
use std::collections::BTreeSet;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{symlink, PermissionsExt};

fn record(links: &[(PathBuf, Option<&str>)]) -> Record {
    let run = Run { pid: 1, start: 2, boot: "b".to_string() };
    let link = |target: &Option<&str>| Link { target: target.map(PathBuf::from), runs: BTreeSet::from(["id".to_string()]) };
    Record {
        links: links.iter().map(|(path, target)| (path.clone(), link(target))).collect(),
        runs: BTreeMap::from([("id".to_string(), run)]),
    }
}

fn base() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    (temp, base)
}

#[test]
fn records_round_trip_including_odd_names() {
    let odd = PathBuf::from(std::ffi::OsString::from_vec(b"/p/100%/\xff\xe4\xb8\xad\n".to_vec()));
    let original = record(&[(odd, Some("../目標")), (PathBuf::from("/x"), None)]);
    assert_eq!(Record::parse(original.to_json().as_bytes()).unwrap(), original);
}

#[test]
fn malformed_records_are_rejected() {
    let good = record(&[(PathBuf::from("/x"), Some("t"))]).to_json();
    assert!(Record::parse(good.as_bytes()).is_ok());
    for (from, to) in [("\"version\": 1", "\"version\": 2"), ("\"/x\"", "\"x\""), ("\"/x\"", "\"/%Z\""), ("\"t\"", "\"\""), ("\"runs\": {", "\"extra\": 1, \"runs\": {")] {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good);
        assert!(Record::parse(bad.as_bytes()).is_err(), "{bad}");
    }
    let mut orphan = record(&[(PathBuf::from("/x"), None)]);
    orphan.runs.clear();
    assert!(Record::parse(orphan.to_json().as_bytes()).is_err());
}

#[test]
fn only_private_regular_files_are_trusted() {
    let (_temp, base) = base();
    assert_eq!(load(&base).unwrap(), Record::default());
    let file = base.join(FILE_NAME);
    std::fs::write(&file, record(&[]).to_json()).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(load(&base).is_ok());
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert!(load(&base).unwrap_err().to_string().contains("權限"));
    std::fs::rename(&file, base.join("other")).unwrap();
    symlink("other", &file).unwrap();
    assert!(load(&base).unwrap_err().to_string().contains("符號連結"));
}

/// 已登記的連結用登記的目標，不論現在是別的連結、檔案或不存在；多層時逐層套用。
#[test]
fn registered_targets_replace_whatever_is_there_now() {
    let (_temp, base) = base();
    for dir in ["good", "evil"] {
        std::fs::create_dir(base.join(dir)).unwrap();
    }
    symlink("evil", base.join("inner")).unwrap();
    std::fs::write(base.join("outer"), "").unwrap();
    let expected = Expected::new(&record(&[
        (base.join("inner"), Some("good")),
        (base.join("outer"), Some("inner")),
        (base.join("gone"), Some("good")),
        (base.join("never"), None),
    ]));
    for path in ["inner/f", "outer/f", "gone/f"] {
        let walk = expected.walk(Path::new(path), &base).unwrap();
        assert_eq!((walk.path, walk.registered), (base.join("good/f"), true), "{path}");
    }
    let links = expected.walk(Path::new("outer"), &base).unwrap().links;
    assert_eq!(links, [("outer", "inner"), ("inner", "good")].map(|(l, t)| (base.join(l), PathBuf::from(t))));

    assert_eq!(expected.walk(Path::new("never/x"), &base).unwrap().path, base.join("never/x"));
    symlink("evil", base.join("never")).unwrap();
    assert_eq!(expected.walk(Path::new("never/x"), &base), Err(Unresolved::Forbidden(base.join("never"))));
    assert_eq!(Expected::default().walk(Path::new("never/x"), &base).unwrap().path, base.join("evil/x"));
}

#[test]
fn reading_without_registrations_matches_the_standard_library() {
    let (_temp, base) = base();
    std::fs::write(base.join("f"), "text").unwrap();
    symlink("f", base.join("link")).unwrap();
    symlink("loop", base.join("loop")).unwrap();
    assert_eq!(read_to_string(&base.join("link")).unwrap(), "text");
    assert_eq!(canonicalize(&base.join("link")).unwrap(), base.join("f"));
    assert_eq!(locate(&base.join("link")), base.join("link"));
    assert_eq!(resolve(&base.join("link/../new")), Some(base.join("new")));
    assert_eq!(resolve(&base.join("loop")), None);
    for path in ["missing", "f/x", "loop", ""] {
        let path = base.join(path);
        assert_eq!(read(&path).unwrap_err().kind(), std::fs::read(&path).unwrap_err().kind(), "{path:?}");
    }
    assert_eq!(read(Path::new("/dev/null")).unwrap(), b"");
}
