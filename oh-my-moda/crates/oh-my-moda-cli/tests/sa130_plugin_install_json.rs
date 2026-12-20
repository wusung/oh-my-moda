//! SA-130 Redo：`ommd plugin install --json` 的 stdout 必須是純 JSON（AC-121-06）。
//! 案例：name@marketplace 純名稱分支、--force 重複安裝分支；兩者 stdout 必僅含一行 JSON 物件，
//! 且含 `commandPrinted`／`commandFailed` 兩個布林欄位，不得混入人類可讀訊息。
//! 全程沙盒：假 HOME、不連外網。

use assert_cmd::Command;
use std::fs;
use std::path::Path;

fn run_plugin_install(home: &Path, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(args)
        .env("HOME", home)
        .env_remove("OMMD_SETTINGS_FILE")
        .timeout(std::time::Duration::from_secs(60))
        .output()
        .expect("run ommd plugin install")
}

/// 斷言 stdout 只有一行 JSON 物件，含兩個布林欄位，無人類可讀訊息污染。
fn assert_stdout_is_pure_json(out: &std::process::Output) {
    assert!(
        out.status.success(),
        "install 非零退出碼\nstderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let non_empty_lines: Vec<&str> = stdout.trim_end().lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(
        non_empty_lines.len(),
        1,
        "stdout 必須只有一行 JSON，實際：{stdout:?}"
    );
    let line = non_empty_lines[0];
    assert!(
        line.starts_with('{') && line.ends_with('}'),
        "stdout 必須是 JSON 物件：{line}"
    );
    assert!(line.contains(r#""commandPrinted":"#), "缺 commandPrinted 欄位：{line}");
    assert!(line.contains(r#""commandFailed":"#), "缺 commandFailed 欄位：{line}");
    assert!(
        !stdout.contains("註冊外掛") && !stdout.contains("Force 重新安裝"),
        "stdout 混入人類可讀訊息：{stdout:?}"
    );
}

/// AC-121-06：name@marketplace 與 --json → stdout 純 JSON，不混入「註冊外掛 '…'（來源：…）」。
#[test]
fn name_at_marketplace_json_stdout_is_pure_json() {
    let home = tempfile::tempdir().unwrap();
    let spec = "sa130-mkt-plugin@sa130-market";
    let out = run_plugin_install(home.path(), &["plugin", "install", "--json", spec]);
    assert_stdout_is_pure_json(&out);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(r#""plugin":"sa130-mkt-plugin""#), "外掛名不符：{stdout}");
    assert!(stdout.contains(r#""source":"sa130-market""#), "來源不符：{stdout}");
    assert!(stdout.contains(r#""commandPrinted":false"#), "commandPrinted 應為 false：{stdout}");
    assert!(stdout.contains(r#""commandFailed":false"#), "commandFailed 應為 false：{stdout}");
}

/// --force 重複安裝時亦不得在 stdout 印「Force 重新安裝外掛：…」。
#[test]
fn force_reinstall_json_stdout_is_pure_json() {
    let home = tempfile::tempdir().unwrap();
    let spec = "sa130-mkt-plugin@sa130-market";
    let registry = home.path().join(".ommd/plugins/registry.json");

    let first = run_plugin_install(home.path(), &["plugin", "install", "--json", spec]);
    assert!(
        first.status.success(),
        "首次安裝應成功\nstderr: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    // 確實已寫入註冊，第二次才會走進 --force 的現有條目分支。
    assert!(registry.is_file(), "註冊檔應已建立：{registry:?}");
    assert!(
        fs::read_to_string(&registry).unwrap().contains("sa130-mkt-plugin"),
        "註冊檔應含首次安裝的外掛"
    );

    let second = run_plugin_install(home.path(), &["plugin", "install", "--json", "--force", spec]);
    assert_stdout_is_pure_json(&second);
    let stdout = String::from_utf8_lossy(&second.stdout);
    assert!(stdout.contains(r#""commandPrinted":false"#), "commandPrinted 應為 false：{stdout}");
    assert!(stdout.contains(r#""commandFailed":false"#), "commandFailed 應為 false：{stdout}");
}
