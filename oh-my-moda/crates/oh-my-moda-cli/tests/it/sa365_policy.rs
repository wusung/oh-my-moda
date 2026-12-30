//! SA-365 第 1 個 commit：管控與計價整合測試（FR-323-24、26、27）。
//!
//! 沿用 `d330_support` 的 `Env`、`Out`、`ACME_KEY`（與 `d330_routing` 共用）。
//! 所有測試皆在隔離行程中以假金鑰與 127.0.0.1 假伺服器執行，不連線實際服務。

#![cfg(target_os = "linux")]

use crate::d330_support::{ACME_KEY, Env, Answer, Out, pong, text};
use serde_json::{json, Value};

/// 從 stdout 找第一行以 `{` 開頭的內容並解析 JSON，回傳 `modelUsage.<model>.costBasis`。
fn cost_basis_of(out: &Out, model: &str) -> String {
    let line = out
        .all
        .lines()
        .find(|l| l.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("輸出沒有 JSON 行：{}", out.all));
    let value: Value = serde_json::from_str(line)
        .unwrap_or_else(|e| panic!("輸出不是 JSON：{e}\n{line}", line = line));
    value["modelUsage"][model]["costBasis"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

/// AC-21：availableModels / deniedModels 對自訂供應商模型生效。
#[test]
fn ac21_available_and_denied_models_block_custom_provider() {
    // availableModels: ["opus"] → --model acme/m1 → 結束碼 1，acme 收到 0 個請求
    let env = Env::new(pong, json!({"availableModels": ["opus"]}));
    env.assert_refused(&["--model", "acme/m1", "-p", "hi"], &[], "不在 availableModels");

    // deniedModels 只在 managed 設定生效：["m1"] → 結束碼 1，兩邊都收到 0 個請求
    let env = Env::new(pong, json!({}));
    std::fs::write(env.sb.path("managed.json"), json!({"deniedModels": ["m1"]}).to_string()).unwrap();
    env.assert_refused(&["--model", "acme/m1", "-p", "hi"], &[], "被 deniedModels");
    // 對照：managed 沒有這個設定 → 由 acme 回答
    std::fs::write(env.sb.path("managed.json"), "{}").unwrap();
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!((out.code, env.acme.models()), (Some(0), vec!["m1".to_string()]), "{}", out.all);

    // 對照 availableModels: ["acme/m1"] → 成功，acme 收到請求，moda 0
    let env = Env::new(pong, json!({"availableModels": ["acme/m1"]}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.acme.models(), ["m1"], "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
}

/// 別名：OMMD_DEFAULT_OPUS_MODEL=acme/m1 與 availableModels: ["opus"]，--model opus 被拒。
#[test]
fn sa365_alias_expansion_blocked_by_policy() {
    let env = Env::new(pong, json!({"availableModels": ["opus"]}));
    env.assert_refused(
        &["--model", "opus", "-p", "hi"],
        &[("OMMD_DEFAULT_OPUS_MODEL", Some("acme/m1"))],
        "不在 availableModels",
    );
    assert_eq!(env.acme.hits(), 0, "自訂供應商不應收到任何請求");
}

/// AC-20：主模型為自訂供應商且無單價時，costBasis 為 unknown；
/// 加 --max-budget-usd 5 時 stderr 印警告；moda 模型沒有這行。
#[test]
fn ac20_custom_provider_cost_basis_unknown_and_budget_warning() {
    let env = Env::with_acme(pong, json!({"models": {"claude-opus-5": {}}}));
    let out = env.run(
        &["-p", "--output-format", "json", "--model", "acme/claude-opus-5"],
        &[],
        "hi",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(cost_basis_of(&out, "acme/claude-opus-5"), "unknown", "{}", out.all);

    // 加 --max-budget-usd 5 → stderr 有警告
    let out = env.run(
        &[
            "-p",
            "--output-format",
            "json",
            "--model",
            "acme/claude-opus-5",
            "--max-budget-usd",
            "5",
        ],
        &[],
        "hi",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        out.all.contains("warning: no price is configured for 'acme/claude-opus-5'; --max-budget-usd uses an estimated default price"),
        "{}",
        out.all
    );
    // 金鑰不得出現在輸出
    assert!(!out.all.contains(ACME_KEY), "{}", out.all);

    // 對照：--model m1（moda 的模型，有單價）加 --max-budget-usd 5，沒有警告
    let env = Env::new(pong, json!({}));
    let out = env.run(
        &["-p", "--output-format", "json", "--model", "m1", "--max-budget-usd", "5"],
        &[],
        "hi",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(!out.all.contains("warning: no price is configured"), "{}", out.all);

    // 設定檔 model: acme/claude-opus-5，但 --model m1 → 送出 m1（moda），不應有警告
    let env = Env::new(pong, json!({"model": "acme/claude-opus-5"}));
    let out = env.run(
        &["-p", "--output-format", "json", "--model", "m1", "--max-budget-usd", "5"],
        &[],
        "hi",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(!out.all.contains("warning: no price is configured"), "{}", out.all);
}
