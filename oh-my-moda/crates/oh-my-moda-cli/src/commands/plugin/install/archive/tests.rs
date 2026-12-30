use super::*;

fn url(spec: &str) -> Url {
    Url::parse(spec).unwrap()
}

#[test]
fn directory_names_are_safe() {
    for (file, want) in [
        ("demo.zip", "demo"),
        ("demo-1.2.ZIP", "demo-1.2"),
        ("a b;c.zip", "a-b-c"),
        ("...zip", "plugin"),
        ("....zip", "plugin"),
        ("..", "plugin"),
        (".", "plugin"),
        ("", "plugin"),
        ("外掛.zip", "plugin"),
        ("..%2f..%2fx.zip", "2f..-2fx"),
        (".hidden.zip", "hidden"),
    ] {
        assert_eq!(dir_name(file), want, "{file}");
    }
    assert_eq!(dir_name(&"x".repeat(300)).len(), MAX_NAME);
}

#[test]
fn hash_tells_sources_apart_but_ignores_credentials() {
    let base = url_hash(&url("https://h/a/demo.zip"));
    assert_eq!(base.len(), 16);
    assert_eq!(url_hash(&url("https://user:secret@H:443/a/demo.zip#x")), base);
    for other in ["https://h/b/demo.zip", "http://h/a/demo.zip", "https://i/a/demo.zip", "https://h/a/demo.zip?v=2"] {
        assert_ne!(url_hash(&url(other)), base, "{other}");
    }
    assert_ne!(file_dir(Path::new("/a/demo.zip")).hash, file_dir(Path::new("/b/demo.zip")).hash);
    assert_eq!(file_dir(Path::new("/a/demo.zip")).name, "demo");
    assert_eq!(url_dir(&url("https://h/a/demo.zip?file=other.zip")).name, "demo");
    assert_eq!(url_dir(&url("https://h/")).name, "plugin");
}

#[test]
fn url_names_have_no_credentials_or_query() {
    assert_eq!(url_name("https://h/a/demo.zip"), "https://h/a/demo.zip");
    assert_eq!(url_name("http://user:secret@h/demo.zip"), "http://h/demo.zip");
    let (one, two) = (url_name("https://h/demo.zip?token=secret"), url_name("https://h/demo.zip?token=other"));
    assert!(one.starts_with("https://h/demo.zip#") && !one.contains("secret"), "{one}");
    assert_ne!(one, two);
    let shown = Archive::Url("http://user:secret@h/demo.zip?token=t".into()).shown();
    assert_eq!(shown, "http://h/demo.zip");
    assert!(!Archive::Url("http://user:secret@/x.zip:bad port".into()).shown().contains("secret"));
}

#[test]
fn destination_must_be_below_the_archive_directory() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let base = root.join(ARCHIVE_DIR);
    assert!(ensure_inside(&root, &base.join("0123")).is_ok());
    for bad in [root.clone(), base.clone(), base.join(".."), base.join("../git"), root.join("git/x"), PathBuf::from("/elsewhere")] {
        assert!(ensure_inside(&root, &bad).is_err(), "{}", bad.display());
    }
    std::fs::create_dir(&base).unwrap();
    assert!(ensure_inside(&root, &base.join("0123")).is_ok());
}

#[cfg(unix)]
#[test]
fn archive_directory_must_not_link_elsewhere() {
    let (dir, outside) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let root = dir.path().canonicalize().unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join(ARCHIVE_DIR)).unwrap();
    assert!(ensure_inside(&root, &root.join(ARCHIVE_DIR).join("0123")).is_err());
}
