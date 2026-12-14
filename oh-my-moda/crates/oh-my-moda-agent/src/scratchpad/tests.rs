use super::*;
use std::path::{Path, PathBuf};
use std::env;

/// 臨時把 HOME 與 TMPDIR 導向隔離目錄，避免干擾真實環境。
fn isolated_env() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let tmpdir = tmp.path().join("tmp");
    unsafe {
        env::set_var("HOME", &home);
        env::set_var("TMPDIR", &tmpdir);
    }
    env::remove_var("OMMD_TMPDIR");
    (tmp, tmpdir)
}

#[test]
fn scratchpad_disabled_when_tmpdir_unwritable() {
    let _tmp = isolated_env();
    // 設定一個不可寫的根目錄。
    let ro = tempfile::tempdir().unwrap().path().join("ro");
    std::fs::create_dir_all(&ro).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = std::fs::metadata(&ro).unwrap().permissions();
        p.set_mode(0o555);
        std::fs::set_permissions(&ro, p).unwrap();
    }
    unsafe {
        env::set_var("OMMD_TMPDIR", &ro);
    }

    let sp = Scratchpad::new("11111111-1111-1111-1111-111111111111");
    assert!(!sp.enabled, "不可寫根目錄應降級為 disabled");
    // session 仍應可用：dir 為空、session_id 仍保留。
    assert_eq!(sp.session_id, "11111111-1111-1111-1111-111111111111");
}

#[test]
fn scratchpad_creates_ommd_uid_layer_with_700() {
    let (_tmp, tmpdir) = isolated_env();
    env::remove_var("OMMD_TMPDIR");
    let cwd = tempfile::tempdir().unwrap().path().to_path_buf();
    let prev = env::current_dir().unwrap();
    env::set_current_dir(&cwd).unwrap();

    let sp = Scratchpad::new("22222222-2222-2222-2222-222222222222");
    env::set_current_dir(prev).unwrap();

    assert!(sp.enabled, "應成功建立 scratchpad");
    assert!(sp.dir.exists(), "scratchpad 目錄應存在: {:?}", sp.dir);
    assert!(sp.dir.ends_with("scratchpad"));
    // 路徑包含 omod-<uid> 與 slug 與 session-id。
    let s = sp.dir.to_string_lossy().to_string();
    assert!(s.contains("ommd-"), "路徑應包含 omod-<uid> 層: {s}");
    assert!(s.contains("22222222-2222-2222-2222-222222222222"));

    // omod-<uid> 層權限應為 0700。
    let uid_root = sp.dir.parent().unwrap().parent().unwrap().parent().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = std::fs::metadata(uid_root).unwrap();
        assert_eq!(meta.permissions().mode() & 0o777, 0o700, "omod-<uid> 權限應為 0700");
    }
}

#[test]
fn scratchpad_slug_replaces_non_alphanumeric() {
    let (_tmp, _tmpdir) = isolated_env();
    env::remove_var("OMMD_TMPDIR");
    let cwd = PathBuf::from("/tmp/my project-1.0");
    let prev = env::current_dir().unwrap();
    // 無法輕易改 cwd，直接驗證 slugify。
    let slug = slugify(&cwd);
    assert_eq!(slug, "-tmp-my-project-1-0", "非英數字元應替換為 `-`，依規格「所有非 [A-Za-z0-9] → `-`」：{slug}");
    let _ = prev;
}

#[test]
fn scratchpad_is_within() {
    let (_tmp, _tmpdir) = isolated_env();
    env::remove_var("OMMD_TMPDIR");
    let sp = Scratchpad {
        dir: PathBuf::from("/tmp/ommd-1000/abc/sid/scratchpad"),
        enabled: true,
        session_id: "sid".to_string(),
    };
    assert!(sp.is_within(Path::new("/tmp/ommd-1000/abc/sid/scratchpad/draft.txt")));
    assert!(sp.is_within(&sp.dir));
    assert!(!sp.is_within(Path::new("/tmp/ommd-1000/abc/sid/other.txt")));
    assert!(!sp.is_within(Path::new("/tmp/other/scratchpad/x")));
}

#[test]
fn scratchpad_disabled_is_not_within() {
    let sp = Scratchpad::default();
    assert!(!sp.enabled);
    assert!(!sp.is_within(Path::new("/any/path")));
}

#[test]
fn scratchpad_prompt_section_none_when_disabled() {
    let sp = Scratchpad::default();
    assert!(sp.prompt_section().is_none());
}

#[test]
fn scratchpad_prompt_section_contains_path_when_enabled() {
    let sp = Scratchpad {
        dir: PathBuf::from("/tmp/ommd-1000/abc/sid/scratchpad"),
        enabled: true,
        session_id: "sid".to_string(),
    };
    let section = sp.prompt_section().unwrap();
    assert!(section.contains("/tmp/ommd-1000/abc/sid/scratchpad"));
    assert!(section.contains("deliverables back to the project"));
}

#[cfg(windows)]
#[test]
fn scratchpad_windows_hash16_stable_and_hex16() {
    let slug = b"/tmp/my project-1.0";
    let h1 = sha256_hex16(slug);
    let h2 = sha256_hex16(slug);
    assert_eq!(h1, h2, "同一 slug 的 hash16 必須穩定：{h1} vs {h2}");
    assert_eq!(h1.len(), 16, "hash16 應為 16 個字元：{h1}");
    assert!(
        h1.as_bytes().iter().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')),
        "hash16 應僅含小寫 hex：{h1}"
    );
}

#[cfg(windows)]
#[test]
fn scratchpad_windows_path_uses_backslash_and_scratchpad() {
    let root = PathBuf::from(r"C:\tmp");
    let hash16 = sha256_hex16(b"my-project");
    let dir = root.join("ommd").join(hash16).join("sid-1").join("scratchpad");
    let s = dir.to_string_lossy().to_string();
    assert!(s.contains(r"\ommd\"), "Windows 路徑應含 \\ommd\\：{s}");
    assert!(s.contains(r"\scratchpad"), "Windows 路徑應以 scratchpad 結尾：{s}");
    assert!(!s.contains('/'), "Windows 路徑不應出現正斜線：{s}");
}
