use super::*;
use oh_my_moda_config::permission_rules::RuleDecision;
use serde_json::json;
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

/// AC-197-07／FR-197-09：路徑上任何一層是符號連結（含懸空）或一般檔案 → 停用，且不在連結目標內建立東西。
#[cfg(unix)]
#[test]
fn scratchpad_disabled_when_any_level_is_a_symlink_or_file() {
    for level in ["tree", "tree/p", "tree/p/sid", "tree/p/sid/scratchpad"] {
        for kind in ["dir", "dangling", "file"] {
            let tmp = tempfile::tempdir().unwrap();
            let (victim, at) = (tmp.path().join("victim"), tmp.path().join(level));
            std::fs::create_dir(&victim).unwrap();
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            match kind {
                "file" => std::fs::write(&at, "x").unwrap(),
                "dir" => std::os::unix::fs::symlink(&victim, &at).unwrap(),
                _ => std::os::unix::fs::symlink(victim.join("none"), &at).unwrap(),
            }
            let got = create_tree(&tmp.path().join("tree"), "p", "sid");
            assert!(got.is_err(), "{level} {kind}: {got:?}");
            assert_eq!(std::fs::read_dir(&victim).unwrap().count(), 0, "{level} {kind}");
        }
    }
}

/// 既有目錄沿用（同一 session 續接），內容不變。
#[test]
fn scratchpad_reuses_existing_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let tree = tmp.path().join("root/tree");
    let dir = create_tree(&tree, "p", "sid").unwrap();
    std::fs::write(dir.join("k"), "x").unwrap();
    assert_eq!(create_tree(&tree, "p", "sid").unwrap(), dir);
    assert!(dir.join("k").exists());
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

/// `<tmp>/pad` 為 scratchpad，`<tmp>/out` 為外部目錄；cwd 為 `<tmp>`。
struct Pad {
    tmp: tempfile::TempDir,
    dir: PathBuf,
}

impl Pad {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("pad");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::create_dir(tmp.path().join("out")).unwrap();
        std::fs::write(dir.join("draft.txt"), "x").unwrap();
        Self { tmp, dir }
    }

    fn exempts(&self, tool: &str, args: serde_json::Value) -> bool {
        exempts_permission(Some(&self.dir), &RuleDecision::Unmatched, tool, &args, self.tmp.path())
    }

    /// 以 read、write、edit 三個工具判斷同一路徑，結果必須一致。
    fn path(&self, path: impl AsRef<Path>) -> bool {
        let got = ["read", "write", "edit"].map(|t| self.exempts(t, json!({"path": path.as_ref()})));
        assert!(got.iter().all(|g| *g == got[0]), "{:?}: {got:?}", path.as_ref());
        got[0]
    }
}

/// REQ-197-02：scratchpad 內路徑豁免；deny 規則優先；停用或路徑在外不豁免。
#[test]
fn scratchpad_exempts_permission_rules() {
    let pad = Pad::new();
    let inside = json!({"path": pad.dir.join("draft.txt")});
    let deny = RuleDecision::Deny("Write(*)".to_string());
    let none = RuleDecision::Unmatched;
    let cwd = pad.tmp.path();
    assert!(exempts_permission(Some(&pad.dir), &none, "write", &inside, cwd));
    assert!(!exempts_permission(Some(&pad.dir), &deny, "write", &inside, cwd), "deny 規則仍優先");
    assert!(!exempts_permission(None, &none, "write", &inside, cwd), "停用時不豁免");
    assert!(!pad.path("/etc/passwd"));
    assert!(!pad.path(""));
    assert!(!pad.exempts("write", json!({})));
}

/// D-164：清單外的工具不豁免，即使參數以 scratchpad 路徑開頭。
#[test]
fn scratchpad_exempts_only_file_tools() {
    let pad = Pad::new();
    let (dir, out) = (pad.dir.display(), pad.tmp.path().join("out/leak"));
    for sep in ["; ", " && ", "\n", " | tee "] {
        let command = format!("{dir}/x{sep}touch {}", out.display());
        assert!(!pad.exempts("bash", json!({"command": command})), "{command}");
    }
    assert!(!pad.exempts("bash", json!({"command": format!("{dir}/draft.txt")})));
    for tool in ["bash", "grep", "glob", "fs", "mcp", "Write", "unknown"] {
        let args = json!({"operation": "write", "path": pad.dir.join("draft.txt")});
        assert!(!pad.exempts(tool, args), "{tool}");
    }
}

/// D-164：scratchpad 內既有、尚不存在（含多層）與相對路徑都豁免。
#[test]
fn scratchpad_exempts_paths_inside() {
    let pad = Pad::new();
    for path in ["draft.txt", "new.txt", "a/b/c/new.txt", "sub/../new.txt", "sub/./new.txt", ""] {
        assert!(pad.path(pad.dir.join(path)), "{path}");
    }
    assert!(pad.path("pad/new.txt"), "相對路徑以 cwd 解析");
    assert!(!pad.path("new.txt"), "cwd 不在 scratchpad 內");
    assert!(!pad.path("~/new.txt"), "工具不展開 `~`");
}

/// D-164：以 `..` 離開或名稱相近的目錄不豁免。
#[test]
fn scratchpad_does_not_exempt_paths_outside() {
    let pad = Pad::new();
    std::fs::create_dir(pad.tmp.path().join("pad-evil")).unwrap();
    for path in ["../out/leak", "sub/../../out/leak", "new/../../out/leak", "new/../ok.txt", ".."] {
        assert!(!pad.path(pad.dir.join(path)), "{path}");
    }
    assert!(!pad.path("pad/../out/leak"));
    assert!(!pad.path("pad-evil/x"), "名稱相近的兄弟目錄");
}

/// D-164：連結以實際指向的位置判斷；懸空或循環的連結不豁免。
#[cfg(unix)]
#[test]
fn scratchpad_resolves_symlinks_before_comparing() {
    use std::os::unix::fs::symlink;
    let pad = Pad::new();
    let out = pad.tmp.path().join("out");
    std::fs::write(out.join("file"), "x").unwrap();
    symlink(&out, pad.dir.join("dir_link")).unwrap();
    symlink(out.join("file"), pad.dir.join("file_link")).unwrap();
    symlink(out.join("leak"), pad.dir.join("dangling")).unwrap();
    symlink(pad.dir.join("loop"), pad.dir.join("loop")).unwrap();
    symlink(pad.dir.join("sub"), pad.dir.join("inner")).unwrap();
    let outside = [
        "dir_link", "dir_link/leak", "dir_link/a/b", "dir_link/../leak", "file_link", "dangling", "dangling/", "dangling/x", "loop",
    ];
    for path in outside {
        assert!(!pad.path(pad.dir.join(path)), "{path}");
    }
    assert!(pad.path(pad.dir.join("inner/new.txt")), "指向 scratchpad 內的連結");
    symlink(&pad.dir, out.join("back")).unwrap();
    assert!(pad.path(out.join("back/new.txt")), "由外部連結進入 scratchpad");
}

/// D-164：scratchpad 根目錄本身位於連結之下（例如 TMPDIR 是連結）。
#[cfg(unix)]
#[test]
fn scratchpad_root_may_be_under_a_symlink() {
    let pad = Pad::new();
    let link = pad.tmp.path().join("tmp_link");
    std::os::unix::fs::symlink(pad.tmp.path(), &link).unwrap();
    let dir = link.join("pad");
    let exempts = |path: PathBuf| {
        exempts_permission(Some(&dir), &RuleDecision::Unmatched, "write", &json!({"path": path}), pad.tmp.path())
    };
    assert!(exempts(dir.join("a/new.txt")));
    assert!(exempts(pad.dir.join("a/new.txt")), "同一位置的實際路徑");
    assert!(!exempts(dir.join("../out/leak")));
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
