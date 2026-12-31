//! SA-365 第 2 個 commit：模型檢查與清單整合測試（FR-323-10、11、22、40、41）。
//!
//! 沿用 `d330_support` 的 `Env`、`Out`、`pong`（與 `d330_routing` 共用）。
//! 所有測試皆在隔離行程中以假金鑰與 127.0.0.1 假伺服器執行，不連線實際服務。

#![cfg(target_os = "linux")]

use crate::d330_support::{ACME_KEY, Answer, Env, pong, Stub, text, tool};
use serde_json::{json, Map};
use std::path::PathBuf;

/// `heads()` 中以 `GET ` 開頭的請求數量。
fn gets(stub: &Stub) -> usize {
    stub.heads().iter().filter(|h| h.starts_with("GET ")).count()
}

/// `out.all.lines()` 中去空白後與 `exact` 完全相等的行數。
fn line_count(all: &str, exact: &str) -> usize {
    all.lines().filter(|l| l.trim() == exact).count()
}

/// 標頭區中某個標頭的值；名稱不分大小寫。
fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// acme 用的 X-Team 假值。
const TEAM: &str = "FAKE-TEAM-VALUE-0042";

/// 收集目錄下所有檔案（含子目錄）。
fn collect_files(dir: &std::path::Path, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_files(&p, files);
            } else if p.is_file() {
                files.push(p);
            }
        }
    }
}

/// AC-19：`providers.acme.models` 與 `/models` 查詢的模型可用性檢查。
#[test]
fn ac19_model_availability_check() {
    // 第 1 列：models 有 m1，acme/m1 可用，不查詢 /models。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(gets(&env.acme), 0, "{}", out.all);
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 2 列：models 有 m1，acme/m2 不在 models，查詢 /models 後可用。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(gets(&env.acme), 1, "{}", out.all);
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 3 列：acme/m3 不在 models，查詢 /models 後仍不可用 → 結束碼 1、
    // 輸出含 acme/m3 與 providers.acme.models，posts 0。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let out = env.run(&["--model", "acme/m3", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(out.all.contains("acme/m3"), "{}", out.all);
    assert!(out.all.contains("providers.acme.models"), "{}", out.all);
    assert_eq!(env.acme.posts().len(), 0, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 4 列：/models 回 404，acme/m2 報錯，posts 0。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    env.acme.set_models(404, json!({}));
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert_eq!(env.acme.posts().len(), 0, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 5 列：/models 回 404，acme/m1 在 models 內 → 可用（不查詢）。
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    env.acme.set_models(404, json!({}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 6 列：acme baseURL 指向不存在的埠 9，acme/m2 結束碼 1、輸出含 not available at provider。
    let env = Env::with_acme(
        pong,
        json!({"models": {"m1": {}}, "baseURL": "http://127.0.0.1:9/v1"}),
    );
    let out = env.run(&["--model", "acme/m2", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(out.all.contains("not available at provider"), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);

    // 第 7 列：acme/m1 在 models 內 → 可用，輸出不含 not available at provider（不檢查結束碼）。
    let env = Env::with_acme(
        pong,
        json!({"models": {"m1": {}}, "baseURL": "http://127.0.0.1:9/v1"}),
    );
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert!(!out.all.contains("not available at provider"), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
}

/// `--list-models` 列出 moda 與各自訂供應商。
#[test]
fn list_models_covers_moda_and_custom_providers() {
    // 第 1 列：預設。
    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(line_count(&out.all, "m1"), 1, "{}", out.all);
    assert_eq!(line_count(&out.all, "acme/m1"), 1, "{}", out.all);

    // 第 2 列：acme /models 回 500。
    let env = Env::with_acme(pong, json!({}));
    env.acme.set_models(500, json!({}));
    let out = env.run(&["--list-models"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(line_count(&out.all, "m1") >= 1, "{}", out.all);
    assert!(out.all.contains("ommd: acme:"), "{}", out.all);
    assert_eq!(line_count(&out.all, "acme/m1"), 0, "{}", out.all);

    // 第 3 列：無 moda 金鑰。
    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["--list-models"], &[("OMMD_AUTH_TOKEN", None)], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
    assert!(out.all.contains("ommd: moda:"), "{}", out.all);
    assert!(line_count(&out.all, "acme/m1") >= 1, "{}", out.all);

    // 第 4 列：第 2、3 列同時成立 → 結束碼 1。
    let env = Env::with_acme(pong, json!({}));
    env.acme.set_models(500, json!({}));
    let out = env.run(&["--list-models"], &[("OMMD_AUTH_TOKEN", None)], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
}

/// A. ac42：X-Team 假值只寫給 acme，不寫給 moda，也不出現在輸出。
#[test]
fn ac42_headers_go_only_to_their_provider() {
    let env = Env::with_acme(pong, json!({"headers": {"X-Team": TEAM}, "models": {"m1": {}}}));
    let out_lm = env.run(&["--list-models"], &[], "");
    assert_eq!(out_lm.code, Some(0), "{}", out_lm.all);
    let out_chat = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out_chat.code, Some(0), "{}", out_chat.all);
    assert!(gets(&env.acme) >= 1, "{}", out_chat.all);
    assert!(env.acme.posts().len() >= 1, "{}", out_chat.all);
    for head in &env.acme.heads() {
        assert_eq!(header(head, "x-team"), Some(TEAM), "{}", out_chat.all);
    }
    assert!(env.moda.hits() >= 1, "{}", out_lm.all);
    for head in &env.moda.heads() {
        assert_ne!(header(head, "x-team"), Some(TEAM), "{}", out_lm.all);
    }
    assert!(!out_lm.all.contains(TEAM), "{}", out_lm.all);
    assert!(!out_chat.all.contains(TEAM), "{}", out_chat.all);

    let env2 = Env::with_acme(pong, json!({"headers": {"X-Team": TEAM}, "models": {"m1": {}}}));
    let out_m1 = env2.run(&["--model", "m1", "-p", "hi"], &[], "");
    assert_eq!(out_m1.code, Some(0), "{}", out_m1.all);
    assert!(env2.moda.posts().len() >= 1, "{}", out_m1.all);
    assert_eq!(env2.acme.hits(), 0, "{}", out_m1.all);
    for head in &env2.moda.heads() {
        assert!(!head.contains(TEAM), "{}", out_m1.all);
    }
    assert!(!out_m1.all.contains(TEAM), "{}", out_m1.all);
}

/// B. ac42：標頭假值不寫入 debug log、sessions 檔案、doctor。
#[test]
fn ac42_header_values_are_not_written_anywhere() {
    let env = Env::with_acme(pong, json!({"headers": {"X-Team": TEAM}, "models": {"m1": {}}}));
    let log = env.sb.path("debug.log");
    let out = env.run(
        &["--debug", "--debug-file", log.to_str().unwrap(), "--model", "acme/m1", "-p", "hi"],
        &[],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(env.acme.posts().len() >= 1, "{}", out.all);
    let debug_content = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(!debug_content.is_empty(), "debug log 為空：{}", out.all);
    assert!(!debug_content.contains(TEAM), "{}", debug_content);
    assert!(!debug_content.contains(ACME_KEY), "{}", debug_content);
    let sessions = env.sb.path("sessions");
    let mut files = Vec::new();
    collect_files(&sessions, &mut files);
    assert!(!files.is_empty(), "sessions 沒有檔案：{}", out.all);
    for f in &files {
        let bytes = std::fs::read(f).unwrap_or_default();
        let content = String::from_utf8_lossy(&bytes);
        assert!(!content.contains(TEAM), "{:?} 含 TEAM", f);
        assert!(!content.contains(ACME_KEY), "{:?} 含 ACME_KEY", f);
    }
    let doctor = env.run(&["doctor"], &[], "");
    assert_eq!(doctor.code, Some(0), "{}", doctor.all);
    assert!(doctor.all.contains("- acme: "), "{}", doctor.all);
    assert!(!doctor.all.contains(TEAM), "{}", doctor.all);
}

/// C. ac43：禁用標頭使供應商停用，值與名稱不外洩。
#[test]
fn ac43_forbidden_headers_disable_the_provider() {
    let cases: &[(&str, &str, &str)] = &[
        ("authorization", "FAKE-HEADER-VALUE-0043", "FAKE-HEADER-VALUE-0043"),
        ("HOST", "FAKE-HEADER-VALUE-0043", "FAKE-HEADER-VALUE-0043"),
        ("Content-Type", "FAKE-HEADER-VALUE-0043", "FAKE-HEADER-VALUE-0043"),
        ("user-agent", "FAKE-HEADER-VALUE-0043", "FAKE-HEADER-VALUE-0043"),
        ("X-Line", "FAKE-HEADER\nVALUE-0043", "VALUE-0043"),
    ];
    for (name, value, hidden) in cases {
        let mut headers = Map::new();
        headers.insert(name.to_string(), json!(value));
        let env = Env::with_acme(
            pong,
            json!({"headers": headers, "models": {"m1": {}}}),
        );
        let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
        assert_eq!(out.code, Some(1), "{name}: {}", out.all);
        assert!(
            out.all.contains("provider 'acme' is disabled: headers"),
            "{name}: {}",
            out.all
        );
        assert!(
            out.all.to_ascii_lowercase().contains(&name.to_ascii_lowercase()),
            "{name}: {}",
            out.all
        );
        assert!(!out.all.contains(hidden), "{name}: {}", out.all);
        assert_eq!(env.acme.hits(), 0, "{name}: {}", out.all);

        let env2 = Env::with_acme(
            pong,
            json!({"headers": headers, "models": {"m1": {}}}),
        );
        let out2 = env2.run(&["--model", "m1", "-p", "hi"], &[], "");
        assert_eq!(out2.code, Some(0), "{name} moda: {}", out2.all);
        let lower = out2.all.to_ascii_lowercase();
        assert!(
            lower.lines().any(|l| l.contains("acme") && l.contains("headers") && l.contains(&name.to_ascii_lowercase())),
            "{name} moda: {}",
            out2.all
        );
        assert!(!out2.all.contains(hidden), "{name} moda: {}", out2.all);
    }
    // 對照：X-Ok 正常。
    let env = Env::with_acme(
        pong,
        json!({"headers": {"X-Ok": "ok"}, "models": {"m1": {}}}),
    );
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(!out.all.contains("is disabled"), "{}", out.all);
}

/// D. ac44：User-Agent 等於 ommd/<版本>。
#[test]
fn ac44_user_agent_is_the_ommd_version() {
    let env = Env::with_acme(pong, json!({"models": {"m1": {}}}));
    let version_out = env.run(&["--version"], &[], "");
    assert_eq!(version_out.code, Some(0), "{}", version_out.all);
    let version = version_out
        .all
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .next()
        .unwrap_or("");
    assert!(
        version.chars().next().map_or(false, |c| c.is_ascii_digit()),
        "{}",
        version_out.all
    );
    let expected = format!("ommd/{version}");

    let out_lm = env.run(&["--list-models"], &[], "");
    assert_eq!(out_lm.code, Some(0), "{}", out_lm.all);
    let out_chat = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!(out_chat.code, Some(0), "{}", out_chat.all);
    assert!(gets(&env.acme) >= 1, "{}", out_chat.all);
    assert!(env.acme.posts().len() >= 1, "{}", out_chat.all);
    for head in &env.acme.heads() {
        assert_eq!(header(head, "user-agent"), Some(expected.as_str()), "{}", out_chat.all);
    }

    // 子代理：提示標記 SA365-SUBAGENT，只做 acme/m1。
    let answer: Answer = |body| {
        let raw = body.to_string();
        if raw.contains("SA365-SUBAGENT") {
            text("SUB-DONE")
        } else if raw.contains("SUB-DONE") {
            text("MAIN-DONE")
        } else {
            tool("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "reviewer"}))
        }
    };
    let env2 = Env::new(answer, json!({}));
    let agents = json!({"reviewer": {"description": "d", "prompt": "SA365-SUBAGENT", "model": "acme/m1"}})
        .to_string();
    let out2 = env2.run(&["-p", "go", "--agents", &agents], &[], "");
    assert_eq!(out2.code, Some(0), "{}", out2.all);
    assert_eq!(env2.acme.posts().len(), 1, "{}", out2.all);
    let heads = env2.acme.heads();
    let head = heads.iter().find(|h| h.starts_with("POST ")).unwrap();
    assert_eq!(header(head, "user-agent"), Some(expected.as_str()), "{}", out2.all);
}

/// E. doctor 的自訂供應商區塊與 Defined providers 提示。
#[test]
fn doctor_and_the_provider_hint() {
    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["doctor"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        out.all.contains("- acme: 127.0.0.1, key: providers.acme.apiKey"),
        "{}",
        out.all
    );
    assert_eq!(env.acme.hits(), 0, "{}", out.all);

    let env = Env::new(pong, json!({}));
    env.sb.settings(json!({
        "providers": {"acme": {"baseURL": format!("http://127.0.0.1:{}/v1", env.acme.port)}}
    }));
    let out = env.run(&["doctor"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains("- acme: 127.0.0.1, key: none"), "{}", out.all);
    assert_eq!(env.acme.hits(), 0, "{}", out.all);

    let env = Env::new(pong, json!({"providers": {"acme": {"apiKey": ACME_KEY}}}));
    let out = env.run(&["doctor"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains("- acme: disabled — "), "{}", out.all);
    assert_eq!(env.acme.hits(), 0, "{}", out.all);

    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["--model", "nope/x", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(out.all.contains("Defined providers: acme"), "{}", out.all);

    let env = Env::with_acme(pong, json!({}));
    let out = env.run(&["--model", "nope", "-p", "hi"], &[], "");
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(!out.all.contains("Defined providers:"), "{}", out.all);
}
