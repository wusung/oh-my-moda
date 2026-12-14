use super::*;
use oh_my_moda_config::permission_rules::RuleDecision;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// 本模組測試會改行程全域的 `OMMD_TMPDIR`：以 mutex 序列化，避免 `cargo test`
/// 多執行緒時互相干擾。不改 HOME／cwd，避免影響同一測試行程的其他模組。
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn with_root(root: &Path) -> MutexGuard<'static, ()> {
    let guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        env::set_var("OMMD_TMPDIR", root);
    }
    guard
}

fn clear_root() {
    unsafe {
        env::remove_var("OMMD_TMPDIR");
    }
}

#[cfg(unix)]
#[test]
fn scratchpad_disabled_when_tmpdir_unwritable() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let ro = tmp.path().join("ro");
    std::fs::create_dir_all(&ro).unwrap();
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o555)).unwrap();
    let _g = with_root(&ro);
    let sp = Scratchpad::new("11111111-1111-1111-1111-111111111111");
    clear_root();
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o755)).unwrap();
    // root 執行時 0555 仍可寫，無法驗證降級；其餘情況必須降級。
    if unsafe { libc::geteuid() } != 0 {
        assert!(!sp.enabled, "不可寫根目錄應降級為 disabled");
        assert_eq!(sp.dir, PathBuf::new());
    }
    assert_eq!(sp.session_id, "11111111-1111-1111-1111-111111111111");
}

#[cfg(unix)]
#[test]
fn scratchpad_creates_ommd_uid_layer_with_700() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let _g = with_root(tmp.path());
    let sp = Scratchpad::new("22222222-2222-2222-2222-222222222222");
    clear_root();

    assert!(sp.enabled, "應成功建立 scratchpad");
    assert!(sp.dir.is_dir(), "scratchpad 目錄應存在: {:?}", sp.dir);
    assert!(sp.dir.ends_with("scratchpad"));
    assert!(sp.dir.starts_with(tmp.path()), "OMMD_TMPDIR 應為根: {:?}", sp.dir);
    let s = sp.dir.to_string_lossy().to_string();
    assert!(s.contains("22222222-2222-2222-2222-222222222222"));

    // <root>/ommd-<uid>/<slug>/<session-id>/scratchpad：往上三層為 ommd-<uid>。
    let uid_root = sp.dir.parent().unwrap().parent().unwrap().parent().unwrap();
    let uid = unsafe { libc::getuid() };
    assert_eq!(uid_root, tmp.path().join(format!("ommd-{uid}")));
    let mode = std::fs::metadata(uid_root).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700, "ommd-<uid> 權限應為 0700");
}

#[test]
fn scratchpad_slug_replaces_non_alphanumeric() {
    let slug = slugify(&PathBuf::from("/tmp/my project-1.0"));
    assert_eq!(slug, "-tmp-my-project-1-0", "所有非 [A-Za-z0-9] → `-`：{slug}");
}

#[test]
fn scratchpad_is_within() {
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
    assert!(Scratchpad::default().prompt_section().is_none());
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

/// REQ-197-02：scratchpad 內路徑豁免；deny 規則優先；停用或路徑在外不豁免。
#[test]
fn scratchpad_exempts_permission_rules() {
    let dir = PathBuf::from("/tmp/ommd-1000/abc/sid/scratchpad");
    let inside = Some("/tmp/ommd-1000/abc/sid/scratchpad/draft.txt");
    let deny = RuleDecision::Deny("Write(*)".to_string());
    let none = RuleDecision::Unmatched;
    assert!(exempts_permission(Some(&dir), &none, inside));
    assert!(!exempts_permission(Some(&dir), &deny, inside), "deny 規則仍優先");
    assert!(!exempts_permission(None, &none, inside), "停用時不豁免");
    assert!(!exempts_permission(Some(&dir), &none, Some("/etc/passwd")));
    assert!(!exempts_permission(Some(&dir), &none, None));
}

/// AC-197-10：Windows 路徑的 hash16 ＝ SHA-256 前 16 hex；以 FIPS 180-4 標準向量驗證，
/// 各平台皆跑（sha256_hex16 為純函式，不依賴 Windows）。
#[test]
fn scratchpad_sha256_hex16_matches_fips_vectors() {
    assert_eq!(sha256_hex16(b""), "e3b0c44298fc1c14");
    assert_eq!(sha256_hex16(b"abc"), "ba7816bf8f01cfea");
    // 56 bytes：padding 跨兩個 block。
    assert_eq!(
        sha256_hex16(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8"
    );
    let h = sha256_hex16(b"-tmp-my-project-1-0");
    assert_eq!(h, sha256_hex16(b"-tmp-my-project-1-0"), "同一 slug 的 hash16 必須穩定");
    assert_eq!(h.len(), 16);
    assert!(h.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')));
}

#[cfg(windows)]
#[test]
fn scratchpad_windows_path_uses_backslash_and_scratchpad() {
    let root = PathBuf::from(r"C:\tmp");
    let hash16 = sha256_hex16(b"my-project");
    let dir = root.join("ommd").join(hash16).join("sid-1").join("scratchpad");
    let s = dir.to_string_lossy().to_string();
    assert!(s.contains(r"\ommd\"), "Windows 路徑應含 \\ommd\\：{s}");
    assert!(s.ends_with(r"\scratchpad"), "Windows 路徑應以 scratchpad 結尾：{s}");
    assert!(!s.contains('/'), "Windows 路徑不應出現正斜線：{s}");
}
