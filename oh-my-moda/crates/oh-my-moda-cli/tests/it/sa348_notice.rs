//! SA-348（REQ-311 批次 1b，裁決 10、11）：升級告知與安裝輸出的整合測試。
//! 登錄檔欄位 `hooks_notified` 缺少時，會話啟動在 stderr 顯示一次並寫回；政策不允許時不顯示也不寫回。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::print;
use serde_json::{Value, json};
use std::path::PathBuf;

const NOTICE: &str = "附有 hook";

/// 建立含 Stop hook 的外掛目錄 `env/<dir>`，manifest 名稱為 `name`。
fn hook_plugin(env: &Env, dir: &str, name: &str) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": name}).to_string()).unwrap();
    std::fs::write(
        root.join("hooks/hooks.json"),
        json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "true"}]}]}}).to_string(),
    )
    .unwrap();
    root
}

/// 寫入舊版登錄檔（沒有 `hooks_notified`）：第一個外掛帶未知欄位，第二個外掛不含 hook。
fn legacy_registry(env: &Env, hook_dir: &PathBuf, plain_dir: &PathBuf) {
    std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
    let registry = json!({"plugins": [
        {"name": "n-hook", "version": "1", "enabled": true, "source": "default", "installed_at": "0",
         "path": hook_dir.to_str().unwrap(), "x-future-field": {"keep": true}},
        {"name": "n-plain", "version": "1", "enabled": true, "source": "default", "installed_at": "0",
         "path": plain_dir.to_str().unwrap()},
    ]});
    env.put("home/.ommd/plugins/registry.json", &registry);
}

fn registry(env: &Env) -> Value {
    serde_json::from_str(&std::fs::read_to_string(env.path("home/.ommd/plugins/registry.json")).unwrap()).unwrap()
}

fn entry<'a>(reg: &'a Value, name: &str) -> &'a Value {
    reg["plugins"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap()
}

/// 第一次啟動顯示一次並寫回；第二次不顯示；未知欄位與其他外掛原樣保留。
#[test]
fn notice_shows_once_and_write_back_keeps_other_fields() {
    let env = Env::new();
    let hook_dir = hook_plugin(&env, "n-hook-dir", "n-hook");
    let plain_dir = env.path("n-plain-dir");
    std::fs::create_dir_all(plain_dir.join(".claude-plugin")).unwrap();
    std::fs::write(plain_dir.join(".claude-plugin/plugin.json"), json!({"name": "n-plain"}).to_string()).unwrap();
    // 沒有技能的外掛會載入失敗（"not found"）；這裡補一個技能，讓它是正常載入、不含 hook 的外掛。
    let skill = plain_dir.join("skills/s");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: n-plain-skill\ndescription: plain\n---\nbody\n").unwrap();
    legacy_registry(&env, &hook_dir, &plain_dir);

    let first = print(&env, &[], &[]);
    assert_eq!(first.code, Some(0), "{}", first.stderr);
    assert_eq!(first.stderr.matches(NOTICE).count(), 1, "第一次應顯示一次：{}", first.stderr);
    assert!(first.stderr.contains("ommd plugin disable n-hook"), "{}", first.stderr);
    assert!(!first.stderr.contains("'n-plain'"), "不含 hook 的外掛不顯示：{}", first.stderr);

    let reg = registry(&env);
    assert_eq!(entry(&reg, "n-hook")["hooks_notified"], json!(true));
    assert_eq!(entry(&reg, "n-hook")["x-future-field"], json!({"keep": true}), "未知欄位須保留");
    assert!(entry(&reg, "n-plain").get("hooks_notified").is_none(), "不含 hook 的外掛不寫回");

    let second = print(&env, &[], &[]);
    assert_eq!(second.code, Some(0), "{}", second.stderr);
    assert_eq!(second.stderr.matches(NOTICE).count(), 0, "第二次不應顯示：{}", second.stderr);
}

/// 政策不允許執行 hook（disableAllHooks）時：不顯示、不寫回。
#[test]
fn notice_is_silent_and_not_written_when_hooks_are_disabled() {
    let env = Env::new();
    let hook_dir = hook_plugin(&env, "n-hook-dir", "n-hook");
    let plain_dir = env.path("n-plain-dir");
    std::fs::create_dir_all(&plain_dir).unwrap();
    legacy_registry(&env, &hook_dir, &plain_dir);
    env.user(&json!({"disableAllHooks": true}));

    let got = print(&env, &[], &[]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(got.stderr.matches(NOTICE).count(), 0, "{}", got.stderr);
    assert!(entry(&registry(&env), "n-hook").get("hooks_notified").is_none(), "不可寫回");
}

/// `plugin install --json` 的 stdout 仍是單一 JSON 物件，含 hooks 欄位（事件 → 數量）；告知文字不進 stdout。
#[test]
fn install_json_stdout_is_a_single_object_with_hook_counts() {
    let env = Env::new();
    let dir = hook_plugin(&env, "n-install", "n-install");
    let out = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .args(["plugin", "install", dir.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let value: Value = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| panic!("stdout 必須是單一 JSON：{e}\n{stdout}"));
    assert_eq!(value["hooks"], json!({"Stop": 1}), "{stdout}");
    assert!(!stdout.contains(NOTICE), "{stdout}");
    assert_eq!(entry(&registry(&env), "n-install")["hooks_notified"], json!(true), "安裝時已告知");
}

/// 舊版登錄檔（單一外掛，沒有 `hooks_notified`）的路徑與外掛目錄；外掛的 Stop hook 複製登錄檔到快照檔。
fn legacy_with_snapshot(env: &Env, snapshot: &PathBuf) -> PathBuf {
    let root = env.path("e6-plugin");
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": "e6"}).to_string()).unwrap();
    let reg = env.path("home/.ommd/plugins/registry.json");
    let hook = format!("cp '{}' '{}'", reg.display(), snapshot.display());
    std::fs::write(
        root.join("hooks/hooks.json"),
        json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": hook}]}]}}).to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
    env.put(
        "home/.ommd/plugins/registry.json",
        &json!({"plugins": [{"name": "e6", "version": "", "enabled": true, "source": "default", "installed_at": "0",
            "path": root.to_str().unwrap()}]}),
    );
    reg
}

/// E6（裁決 11）：告知與寫回先於外掛 hook 的執行：hook 執行時（Stop，回合結束後）登錄檔已含 `hooks_notified`。
/// 同一設定跑兩次：第一次（告知）與第二次（已告知）的 stdout 相同（告知只在 stderr）。
#[test]
fn e6_notice_and_write_back_happen_before_the_hook_and_stdout_is_unchanged() {
    let env = Env::new();
    let snapshot = env.path("e6-snapshot.json");
    let _reg = legacy_with_snapshot(&env, &snapshot);
    let first = print(&env, &[], &[]);
    assert_eq!(first.code, Some(0), "{}", first.stderr);
    assert_eq!(first.stderr.matches(NOTICE).count(), 1, "{}", first.stderr);
    let snap: Value = serde_json::from_str(&std::fs::read_to_string(&snapshot).expect("Stop hook 應執行")).unwrap();
    assert_eq!(snap["plugins"][0]["hooks_notified"], json!(true), "hook 執行時已寫回：{snap}");

    let second = print(&env, &[], &[]);
    assert_eq!(second.code, Some(0), "{}", second.stderr);
    assert_eq!(second.stderr.matches(NOTICE).count(), 0, "{}", second.stderr);
    // 第二次 run 與第一次共用同一個 stub（sa341 計數延續），回覆文字的數字不同；比較時去掉數字，其餘必須相同。
    let digits_removed = |s: &str| s.chars().filter(|c| !c.is_ascii_digit()).collect::<String>();
    assert_eq!(digits_removed(&first.stdout), digits_removed(&second.stdout), "告知不可改變 stdout");
}

/// E6（裁決 11）：登錄檔與其目錄唯讀時，會話照常完成（結束碼 0），hook 仍執行；告知無法寫回，下次會再顯示。
/// 若執行身分可以寫入（例如 root），無法產生唯讀條件，該段會明確說明並略過。
#[test]
fn e6_read_only_registry_does_not_fail_the_session() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let snapshot = env.path("e6-ro-snapshot.json");
    let reg = legacy_with_snapshot(&env, &snapshot);
    let dir = reg.parent().unwrap().to_path_buf();
    // 資料目錄先建好：唯讀時 precheck 無法建立資料目錄（會讓 hook 失敗，不是告知的問題）。
    std::fs::create_dir_all(env.path("home/.ommd/plugins/data/e6")).unwrap();
    std::fs::set_permissions(&reg, std::fs::Permissions::from_mode(0o444)).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let locked = std::fs::OpenOptions::new().append(true).open(&reg).is_err();
    let got = print(&env, &[], &[]);
    let again = print(&env, &[], &[]);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::set_permissions(&reg, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(snapshot.exists(), "唯讀時外掛 hook 仍應執行：{}", got.stderr);
    if locked {
        assert_eq!(got.stderr.matches(NOTICE).count(), 1, "{}", got.stderr);
        assert_eq!(again.stderr.matches(NOTICE).count(), 1, "寫回失敗時下次會再顯示：{}", again.stderr);
    } else {
        eprintln!("e6_read_only: 執行身分可寫入唯讀檔案（例如 root），略過唯讀告知的斷言");
    }
}
