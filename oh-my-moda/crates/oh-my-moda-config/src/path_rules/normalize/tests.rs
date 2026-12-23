use super::linked_start;
use std::path::Path;

/// `PWD` 只有在確實指向目前目錄時才當成起始目錄的另一個名稱。
#[test]
fn pwd_is_used_only_when_it_is_the_same_directory() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    for d in ["p", "o"] {
        std::fs::create_dir(base.join(d)).unwrap();
    }
    std::os::unix::fs::symlink("p", base.join("l")).unwrap();
    let cwd = base.join("p");
    assert_eq!(linked_start(&base.join("l"), &cwd), Some(base.join("l")));
    for stale in [base.join("p"), base.join("o"), base.join("none"), base.join("o/../l"), Path::new("l").to_path_buf()] {
        assert_eq!(linked_start(&stale, &cwd), None, "{}", stale.display());
    }
}
