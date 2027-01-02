//! D-415：`availableModels` 允許清單的送出前把關（與 D-411 同一個 `model_gate.rs`）。
//! D-411 只查封鎖清單；本單補上允許清單。不在 `availableModels` 的模型，一律不送出。
//!
//! 每條路徑跑一對：清單外模型（m2）→ 假伺服器收到 0 個請求；清單內模型（m1）→ 收到請求。
//! 兩次只差目標模型這一個條件。隔離 HOME、127.0.0.1 假伺服器、假金鑰；
//! managed 設定是沙盒內的檔案。

use crate::d217_support::Sandbox;
use crate::d330_support::{pong, Answer, Stub};
use serde_json::{json, Value};
use std::process::Stdio;

/// 允許清單固定為 ["stub", "m1", "acme/m1"]；m2、acme/m2 不在清單內。
const ALLOWED: &[&str] = &["stub", "m1", "acme/m1"];

struct World {
    sb: Sandbox,
    moda: Stub,
    acme: Stub,
}

impl World {
    fn new(answer: Answer, extra: Value) -> Self {
        let w = Self { sb: Sandbox::new(), moda: Stub::start(answer), acme: Stub::chat(pong) };
        let list = ["stub", "m1", "m2", "ok", "acme/m1", "acme/m2", "Opus 5.5", "Opus 5"]
            .map(|id| json!({"id": id}));
        w.moda.set_models(200, json!({"data": list}));
        let mut settings = json!({"providers": {"acme": {
            "apiKey": "FAKE-D415-ACME", "baseURL": format!("http://127.0.0.1:{}/v1", w.acme.port)}}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        w.sb.settings(settings);
        w.available(ALLOWED);
        w
    }

    fn available(&self, list: &[&str]) {
        std::fs::write(self.sb.path("managed.json"), json!({"availableModels": list}).to_string()).unwrap();
    }

    /// `envs` 的值為 `None` 時移除該變數。回傳 stderr。
    fn run(&self, args: &[&str], envs: &[(&str, Option<&str>)]) -> String {
        let mut cmd = self.sb.command(self.moda.port, args);
        for (name, value) in envs {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        let out = cmd.stdin(Stdio::null()).output().unwrap();
        String::from_utf8_lossy(&out.stderr).into_owned()
    }

    /// 所有被假伺服器收到的模型請求名稱（`moda` 與 `acme` 合併）。
    fn sent(&self) -> Vec<String> {
        [self.moda.models(), self.acme.models()].concat()
    }
}

#[track_caller]
fn check(args: &[&str], envs: &[(&str, Option<&str>)], extra: Value, model: &str, expect_sent: bool) {
    let w = World::new(pong, extra);
    let stderr = w.run(args, envs);
    let sent = w.sent();
    let hit = sent.iter().any(|s| s == model);
    assert_eq!(
        hit,
        expect_sent,
        "模型 {model} expect_sent={expect_sent}，實際送出 {:?}\nstderr: {stderr}",
        sent
    );
    if !expect_sent {
        assert!(
            sent.is_empty(),
            "清單外 {model} 應 0 個請求，實際送出 {:?}\nstderr: {stderr}",
            sent
        );
    }
}

/// 代理檔（取不到模型清單時）：代理的 `model` 欄位決定送出的模型。
#[track_caller]
fn agent_list_fails(agent_model: &str, expect_sent: bool) {
    let agent = format!(
        "---\nname: a1\ndescription: probe\nmodel: {}\n---\nprobe agent\n",
        agent_model
    );
    let w = World::new(pong, json!({}));
    write_agent(&w, &agent);
    w.moda.set_models(500, json!({"error": "x"}));
    let _ = w.run(&["-p", "hi", "--agent", "a1"], &[("OMMD_MODEL", None)]);
    let sent = w.sent();
    let hit = sent.iter().any(|s| s == agent_model);
    assert_eq!(
        hit,
        expect_sent,
        "代理 {agent_model} expect_sent={expect_sent}，實際送出 {:?}",
        sent
    );
    if !expect_sent {
        assert!(sent.is_empty(), "代理清單外 {agent_model} 應 0 個請求，實際送出 {:?}", sent);
    }
}

fn write_agent(w: &World, agent: &str) -> std::path::PathBuf {
    let dir = w.sb.path("home/.claude/agents");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a1.md");
    std::fs::write(&path, agent).unwrap();
    path
}

#[test]
fn d415_ommd_model_env() {
    // OMMD_MODEL 指向清單外 → 0 個請求
    check(&["-p", "hi"], &[("OMMD_MODEL", Some("m2"))], json!({}), "m2", false);
    // 只差環境變數值：指向清單內 → 有請求
    check(&["-p", "hi"], &[("OMMD_MODEL", Some("m1"))], json!({}), "m1", true);
}

#[test]
fn d415_cli_model() {
    check(&["--model", "m2", "-p", "hi"], &[], json!({}), "m2", false);
    check(&["--model", "m1", "-p", "hi"], &[], json!({}), "m1", true);
}

#[test]
fn d415_settings_model() {
    check(&["-p", "hi"], &[], json!({"model": "m2"}), "m2", false);
    check(&["-p", "hi"], &[], json!({"model": "m1"}), "m1", true);
}

#[test]
fn d415_alias_env() {
    // 別名 opus 展開為 OMMD_DEFAULT_OPUS_MODEL=m2（清單外）→ 0 個請求
    check(
        &["-p", "hi"],
        &[("OMMD_MODEL", Some("opus")), ("OMMD_DEFAULT_OPUS_MODEL", Some("m2"))],
        json!({}),
        "m2",
        false,
    );
    // 只差 OMMD_DEFAULT_OPUS_MODEL=m1（清單內）→ 有請求
    check(
        &["-p", "hi"],
        &[("OMMD_MODEL", Some("opus")), ("OMMD_DEFAULT_OPUS_MODEL", Some("m1"))],
        json!({}),
        "m1",
        true,
    );
}

#[test]
fn d415_agent_list_fails() {
    // 代理模型 m2（清單外）、取不到模型清單 → 0 個請求
    agent_list_fails("m2", false);
    // 只差代理模型 m1（清單內）→ 有請求
    agent_list_fails("m1", true);
}

#[test]
fn d415_auto_mode_critique() {
    let rules = json!({"autoMode": {"allow": [{"label": "d415:test", "tool": "bash", "pattern": "echo *"}]}});
    check(&["auto-mode", "critique", "--model", "m2"], &[], rules.clone(), "m2", false);
    check(&["auto-mode", "critique", "--model", "m1"], &[], rules, "m1", true);
}

#[test]
fn d415_custom_provider() {
    // 自訂供應商 acme/m2（清單外）→ 0 個請求
    check(&["-p", "hi"], &[("OMMD_MODEL", Some("acme/m2"))], json!({}), "m2", false);
    // 只差 acme/m1（清單內）→ 有請求
    check(&["-p", "hi"], &[("OMMD_MODEL", Some("acme/m1"))], json!({}), "m1", true);
}

#[test]
fn d415_continue() {
    // 建立一個使用 m1 的會話，再 --continue，模型仍在清單內 → 有請求
    {
        let w = World::new(pong, json!({}));
        let _ = w.run(&["-p", "hi"], &[("OMMD_MODEL", Some("stub"))]);
        let _ = w.run(&["--model", "m1", "--continue", "-p", "again"], &[]);
        assert!(
            w.sent().iter().any(|s| s == "m1"),
            "m1 --continue 應有請求，實際送出 {:?}",
            w.sent()
        );
    }
    // 同一路徑，只差 --model m2（清單外）→ 0 個請求
    {
        let w = World::new(pong, json!({}));
        let _ = w.run(&["-p", "hi"], &[("OMMD_MODEL", Some("stub"))]);
        let _ = w.run(&["--model", "m2", "--continue", "-p", "again"], &[]);
        assert!(
            !w.sent().iter().any(|s| s == "m2"),
            "m2 --continue 清單外應 0 個請求，實際送出 {:?}",
            w.sent()
        );
    }
}

