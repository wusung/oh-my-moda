//! SA-448：`-p` 不存在的斜線命令，原文照送模型並在開頭附 system-reminder，結束碼 0。
//! 模型走 common::with_mock_env 的 echo mock；不連真實端點、不碰憑證。

use assert_cmd::Command;
use std::fs;
use std::path::Path;

const REMINDER_MARKER: &str = "The user's message starts with the slash command";

fn ommd(sessions_dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("OMMD_SESSIONS_DIR", sessions_dir);
    crate::common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

fn run_print(sessions_dir: &Path, prompt: &str, extra: &[&str]) -> (bool, String, String) {
    let out = ommd(sessions_dir)
        .args(["-p", prompt])
        .args(extra)
        .output()
        .expect("spawn ommd");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 在隔離 HOME 中建立使用者自訂命令與技能，供既存命令不附提醒的測試使用。
fn setup_user_command_and_skill() {
    let home = crate::common::isolated_home();
    // 使用者自訂命令：~/.claude/commands/sa448mycmd.md
    let cmd_dir = home.join(".claude/commands");
    let _ = fs::create_dir_all(&cmd_dir);
    let _ = fs::write(
        cmd_dir.join("sa448mycmd.md"),
        "---\ndescription: test command\n---\nCMD-BODY $ARGUMENTS",
    );
    // 使用者技能：~/.claude/skills/sa448myskill/SKILL.md（user-invocable: true）
    let skill_dir = home.join(".claude/skills/sa448myskill");
    let _ = fs::create_dir_all(&skill_dir);
    let _ = fs::write(
        skill_dir.join("SKILL.md"),
        "---\ndescription: test skill\nuser-invocable: true\n---\nSKILL-BODY $ARGUMENTS",
    );
}

/// 附提醒：原文照送、結束碼 0、模型請求開頭含 system-reminder。
#[test]
fn unknown_slash_command_gets_reminder_and_original_text() {
    let dir = tempfile::tempdir().unwrap();
    for (prompt, token) in [
        ("/zzz", "/zzz"),
        ("/zzz a", "/zzz"),
        ("/ZZZ a", "/ZZZ"),
        ("/zzz:sub a", "/zzz:sub"),
        ("/zz_9-a b", "/zz_9-a"),
        ("/zzz\n", "/zzz"),
        ("/Init", "/Init"),
    ] {
        let (ok, stdout, stderr) = run_print(dir.path(), prompt, &[]);
        assert!(ok, "expected exit 0 for {prompt:?}; stderr: {stderr}");
        assert!(
            stdout.contains(REMINDER_MARKER) && stdout.contains(token),
            "reminder + original text for {prompt:?}; stdout: {stdout:?}; stderr: {stderr}"
        );
    }
}

/// 不附提醒的邊界：前置空白、非斜線開頭、首段含第二個 `/`、現有路徑、副檔名、
/// 標點、非 ASCII、空段、全形等，皆原文送模型、結束碼 0、不加提醒。
#[test]
fn non_unknown_slash_command_no_reminder() {
    let dir = tempfile::tempdir().unwrap();
    for prompt in [
        "hey /zzz a",
        " /zzz",
        "\n/zzz",      // 前置換行
        "hello\n/zzz", // /zzz 在第二行
        "/usr/bin/env x",
        "/usr",
        "/no/such/file x", // 首段含第二個 /
        "/zzz.md",
        "/zzz,",
        "/ab+c/g",
        "/中文",
        "／zzz", // 全形
        "/",
        "/ hello",
        "// x",
        "!zzz",
    ] {
        let (ok, stdout, stderr) = run_print(dir.path(), prompt, &[]);
        assert!(ok, "expected exit 0 for {prompt:?}; stderr: {stderr}");
        assert!(
            !stdout.contains(REMINDER_MARKER),
            "no reminder for {prompt:?}; stdout: {stdout:?}; stderr: {stderr}"
        );
    }
}

/// `--disable-slash-commands` 時不加提醒。
#[test]
fn disable_slash_commands_no_reminder() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, stdout, stderr) = run_print(dir.path(), "/zzz", &["--disable-slash-commands"]);
    assert!(ok, "expected exit 0; stderr: {stderr}");
    assert!(
        !stdout.contains(REMINDER_MARKER),
        "no reminder with --disable-slash-commands; stdout: {stdout:?}; stderr: {stderr}"
    );
}

/// 既存的使用者自訂命令不附提醒；對照：不存在的名稱會附提醒。
#[test]
fn existing_user_command_no_reminder() {
    setup_user_command_and_skill();
    let dir = tempfile::tempdir().unwrap();
    let (ok, stdout, stderr) = run_print(dir.path(), "/sa448mycmd", &[]);
    assert!(ok, "expected exit 0 for /sa448mycmd; stderr: {stderr}");
    assert!(
        !stdout.contains(REMINDER_MARKER),
        "no reminder for existing user command; stdout: {stdout:?}; stderr: {stderr}"
    );
    let (ok2, stdout2, stderr2) = run_print(dir.path(), "/sa448mycmd_nonexistent", &[]);
    assert!(
        ok2,
        "expected exit 0 for /sa448mycmd_nonexistent; stderr: {stderr2}"
    );
    assert!(
        stdout2.contains(REMINDER_MARKER),
        "reminder for nonexistent command; stdout: {stdout2:?}; stderr: {stderr2}"
    );
}

/// 既存的使用者技能不附提醒；對照：不存在的名稱會附提醒。
#[test]
fn existing_user_skill_no_reminder() {
    setup_user_command_and_skill();
    let dir = tempfile::tempdir().unwrap();
    let (ok, stdout, stderr) = run_print(dir.path(), "/sa448myskill", &[]);
    assert!(ok, "expected exit 0 for /sa448myskill; stderr: {stderr}");
    assert!(
        !stdout.contains(REMINDER_MARKER),
        "no reminder for existing user skill; stdout: {stdout:?}; stderr: {stderr}"
    );
    let (ok2, stdout2, stderr2) = run_print(dir.path(), "/sa448myskill_nonexistent", &[]);
    assert!(
        ok2,
        "expected exit 0 for /sa448myskill_nonexistent; stderr: {stderr2}"
    );
    assert!(
        stdout2.contains(REMINDER_MARKER),
        "reminder for nonexistent skill; stdout: {stdout2:?}; stderr: {stderr2}"
    );
}

/// `--safe-mode` 下使用者技能不可用，但與非 safe-mode 一樣不附 system-reminder；
/// 使用者定義的命令/技能一律以現有流程處理（原文送模型或印不可用說明）。
#[test]
fn safe_mode_user_skill_no_reminder() {
    setup_user_command_and_skill();
    let dir = tempfile::tempdir().unwrap();
    // safe-mode：使用者技能不可用，但不附 system-reminder（與非 safe-mode 一致）
    let (ok, stdout, stderr) = run_print(dir.path(), "/sa448myskill", &["--safe-mode"]);
    assert!(
        ok,
        "expected exit 0 for /sa448myskill --safe-mode; stderr: {stderr}"
    );
    assert!(
        !stdout.contains(REMINDER_MARKER),
        "no reminder for user skill in --safe-mode; stdout: {stdout:?}; stderr: {stderr}"
    );
    // 非 safe-mode：使用者技能可用，不附提醒
    let (ok2, stdout2, stderr2) = run_print(dir.path(), "/sa448myskill", &[]);
    assert!(ok2, "expected exit 0 for /sa448myskill; stderr: {stderr2}");
    assert!(
        !stdout2.contains(REMINDER_MARKER),
        "no reminder for user skill without --safe-mode; stdout: {stdout2:?}; stderr: {stderr2}"
    );
}

/// 既存的外掛命令不附提醒（透過 `is_user_defined` 的 skill catalog 找到 Plugin 來源技能）。
#[test]
fn existing_plugin_command_no_reminder() {
    let plugin_root = tempfile::tempdir().unwrap();
    // 外掛結構：<plugin_dir>/<技能>/SKILL.md，--plugin-dir 指向外掛根目錄
    let plugin_dir = plugin_root.path().join("sa448-plugin");
    let skill_dir = plugin_dir.join("sa448plugin");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: sa448plugin\ndescription: test plugin skill\nuser-invocable: true\n---\nPLUGIN-BODY $ARGUMENTS",
    )
    .unwrap();

    let dir = tempfile::tempdir().unwrap();
    let plugin_arg = plugin_dir.to_str().unwrap().to_string();
    let (ok, stdout, stderr) =
        run_print(dir.path(), "/sa448plugin", &["--plugin-dir", &plugin_arg]);
    assert!(ok, "expected exit 0 for /sa448plugin; stderr: {stderr}");
    assert!(
        !stdout.contains(REMINDER_MARKER),
        "no reminder for existing plugin command; stdout: {stdout:?}; stderr: {stderr}"
    );
    // 對照：不存在的名稱會附提醒
    let (ok2, stdout2, stderr2) = run_print(
        dir.path(),
        "/sa448plugin_nonexistent",
        &["--plugin-dir", &plugin_arg],
    );
    assert!(
        ok2,
        "expected exit 0 for /sa448plugin_nonexistent; stderr: {stderr2}"
    );
    assert!(
        stdout2.contains(REMINDER_MARKER),
        "reminder for nonexistent plugin command; stdout: {stdout2:?}; stderr: {stderr2}"
    );
}

/// 有 `initialPrompt` 時，提醒預pend 到 `prompt_text`（已接 initialPrompt），initialPrompt
/// 與原文皆不遺失：模型請求同時含提醒、initialPrompt 內容與原文。
#[test]
fn initial_prompt_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, stdout, stderr) = run_print(
        dir.path(),
        "/zzz",
        &[
            "--agents",
            r#"{"i":{"description":"d","prompt":"P","initialPrompt":"INITIAL-ZZZ"}}"#,
            "--agent",
            "i",
        ],
    );
    assert!(ok, "expected exit 0; stderr: {stderr}");
    assert!(
        stdout.contains(REMINDER_MARKER)
            && stdout.contains("INITIAL-ZZZ")
            && stdout.contains("/zzz"),
        "reminder + initialPrompt + original text; stdout: {stdout:?}; stderr: {stderr}"
    );
}

/// 提醒的可用清單先列使用者技能（`user-invocable: true`），不列 `user-invocable: false`；
/// `--safe-mode` 下不列使用者技能。
#[test]
fn reminder_list_skills_and_safe_mode() {
    setup_user_command_and_skill();
    // 再加一個 user-invocable: false 的技能，應不出現在清單
    let home = crate::common::isolated_home();
    let reserved_dir = home.join(".claude/skills/sa448reserved");
    let _ = fs::create_dir_all(&reserved_dir);
    let _ = fs::write(
        reserved_dir.join("SKILL.md"),
        "---\ndescription: reserved skill\nuser-invocable: false\n---\nRESERVED-BODY $ARGUMENTS",
    );

    let dir = tempfile::tempdir().unwrap();
    // 非 safe-mode：清單含使用者技能 /sa448myskill，不含 /sa448reserved
    let (ok, stdout, stderr) = run_print(dir.path(), "/zzz", &[]);
    assert!(ok, "expected exit 0; stderr: {stderr}");
    assert!(
        stdout.contains("/sa448myskill"),
        "list contains user skill; stdout: {stdout:?}; stderr: {stderr}"
    );
    assert!(
        !stdout.contains("/sa448reserved"),
        "list excludes user-invocable: false skill; stdout: {stdout:?}; stderr: {stderr}"
    );
    // --safe-mode：清單不含使用者技能
    let (ok2, stdout2, stderr2) = run_print(dir.path(), "/zzz", &["--safe-mode"]);
    assert!(ok2, "expected exit 0 with --safe-mode; stderr: {stderr2}");
    assert!(
        !stdout2.contains("/sa448myskill"),
        "--safe-mode list excludes user skill; stdout: {stdout2:?}; stderr: {stderr2}"
    );
}
