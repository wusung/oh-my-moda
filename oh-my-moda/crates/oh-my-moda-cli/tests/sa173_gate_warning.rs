//! REQ-173 FR-173-09／AC-173-13：權限模式閘門擋下設定檔或 CLI 旗標的要求時，stderr 恰有一行機讀警告，
//! `source` 為絕對路徑。端點指向立即斷線的 127.0.0.1 埠；HOME 與 cwd 皆為 tempdir。

use std::process::{Command, Stdio};
use tempfile::TempDir;

const BYPASS: &str = "permissions.disableBypassPermissionsMode";

/// 專案層（候選路徑相對於 cwd）與使用者層（D-117：放寬權限的 prompts／mode 只有這層有效）。
#[derive(Clone, Copy)]
enum Layer {
    Project,
    User,
}

/// 在 `layer` 寫入 `settings` 後執行 ommd；回傳 (設定檔絕對路徑, stdout, 閘門警告)。
fn run(layer: Layer, settings: &str, args: &[&str]) -> (String, String, Vec<String>) {
    let home = TempDir::new().unwrap();
    let proj = TempDir::new().unwrap();
    // macOS 等平台的 tempdir 可能經 symlink；子行程看到的 cwd 是解析後的路徑。
    let root = proj.path().canonicalize().unwrap();
    let file = match layer {
        Layer::Project => root.join(".claude/settings.json"),
        Layer::User => home.path().join(".ommd/settings.json"),
    };
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, settings).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(args)
        .current_dir(&root)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("OMMD_MANAGED_SETTINGS_FILE", home.path().join("absent.json"))
        .env("ANTHROPIC_BASE_URL", "http://127.0.0.1:9")
        .env("ANTHROPIC_AUTH_TOKEN", "fake")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    // 互動模式把多條啟動警告以「 ; 」合併成一行（FR-249-01）。
    let gate = stderr
        .lines()
        .flat_map(|l| l.split(" ; "))
        .filter(|l| l.contains("permission-mode-gate"))
        .map(str::to_string)
        .collect();
    (file.display().to_string(), String::from_utf8_lossy(&out.stdout).to_string(), gate)
}

/// `-p` 與互動（stdin EOF）都恰有一行完整警告，且不出現在 stdout。
fn assert_one(layer: Layer, settings: &str, flags: &[&str], key: &str, requested: &str) {
    for tail in [&["--model", "m", "-p", "hi"][..], &["--model", "m"][..]] {
        let args = [flags, tail].concat();
        let (file, stdout, gate) = run(layer, settings, &args);
        let want = format!("warning: permission-mode-gate key={key} source={file} requested={requested} fallback=Manual");
        assert_eq!(gate, [want], "args={args:?}");
        assert!(!stdout.contains("permission-mode-gate"), "{stdout}");
    }
}

const GATES: &str = r#"{"disableAutoMode":"disable","permissions":{"disableBypassPermissionsMode":"disable"}}"#;

#[test]
fn permission_mode_flag_warns_once() {
    assert_one(Layer::Project, GATES, &["--permission-mode", "bypassPermissions"], BYPASS, "BypassPermissions");
    assert_one(Layer::Project, GATES, &["--permission-mode", "auto"], "disableAutoMode", "Auto");
}

#[test]
fn prompts_auto_warns_once_from_flag_and_settings() {
    assert_one(Layer::Project, GATES, &["--permission-prompts", "auto"], BYPASS, "prompts:auto");
    let s = r#"{"permissions":{"prompts":"auto","disableBypassPermissionsMode":"disable"}}"#;
    assert_one(Layer::User, s, &[], BYPASS, "prompts:auto");
    assert_one(Layer::User, s, &["--permission-prompts", "auto"], BYPASS, "prompts:auto");
}

#[test]
fn no_gate_warning_without_override() {
    for (settings, flags) in [
        (GATES, &[][..]),
        (GATES, &["--permission-mode", "plan"][..]),
        ("{}", &["--permission-mode", "bypassPermissions"][..]),
        ("{}", &["--permission-prompts", "auto"][..]),
    ] {
        let args = [flags, &["--model", "m", "-p", "hi"][..]].concat();
        let (_, _, gate) = run(Layer::Project, settings, &args);
        assert!(gate.is_empty(), "{args:?}: {gate:?}");
    }
}
