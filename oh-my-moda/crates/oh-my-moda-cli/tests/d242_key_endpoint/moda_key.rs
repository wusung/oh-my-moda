//! FR-184-09：moda 專用金鑰不得送往 `ANTHROPIC_BASE_URL`。

use crate::support::{Output, Sandbox, A, IGNORED, M, O};
use serde_json::{json, Value};

/// moda 專用金鑰的四種來源，與訊息中顯示的名稱。
pub const SOURCES: [&str; 4] = ["MODA_API_KEY", "providers.moda.apiKey", "ommd auth login", "ommd setup-token"];

/// 讓 `<M>` 只來自 `source`。
pub fn with_moda_key(sb: Sandbox, source: &str) -> Sandbox {
    match source {
        "MODA_API_KEY" => return sb.with("MODA_API_KEY", M),
        "providers.moda.apiKey" => {
            sb.write("home/.ommd/settings.json", &json!({"providers": {"moda": {"apiKey": M}}}));
        }
        "ommd auth login" => sb.store_key(M),
        "ommd setup-token" => sb.setup_token(M),
        other => panic!("未知來源：{other}"),
    }
    sb
}

pub fn blocked_message(source: &str) -> String {
    format!(
        "Error: not sending your moda API key to 127.0.0.1.\n\
         The model endpoint comes from ANTHROPIC_BASE_URL, but the key comes from {source}.\n\
         To use this endpoint with ommd, set OMMD_BASE_URL, or model.endpoint in ~/.ommd/settings.json.\n"
    )
}

#[track_caller]
pub fn assert_blocked(sb: &Sandbox, o: &Output, source: &str) {
    assert_eq!((o.code, o.stdout.as_str(), sb.stub.hits()), (Some(1), "", 0), "{source} stderr: {}", o.stderr);
    assert!(o.stderr.contains(&blocked_message(source)), "{source} stderr: {}", o.stderr);
    sb.assert_absent(M, o);
}

/// AC-184-19、20：四種來源，端點寫在 shell 或 `~/.claude/settings.json` 的 `env`。
/// 監聽 `127.0.0.1:4000` 的部分見 `netns.rs`。
#[test]
fn ac19_ac20_every_moda_key_source_is_blocked() {
    for from_claude_env in [false, true] {
        for source in SOURCES {
            let sb = if from_claude_env { Sandbox::new() } else { Sandbox::anthropic_endpoint() };
            if from_claude_env {
                sb.claude_env(json!({"ANTHROPIC_BASE_URL": sb.stub.url()}));
            }
            let sb = with_moda_key(sb, source);
            assert_blocked(&sb, &sb.print("hi"), source);
        }
    }
}

/// 訊息只含主機，不含網址的其他部分。
#[test]
fn message_hides_url_details() {
    let sb = Sandbox::new();
    let url = sb.stub.url().replace("http://", "http://URLUSER:URLPASS@") + "/URLPATH?URLQUERY=1";
    let sb = sb.with("ANTHROPIC_BASE_URL", &url).with("MODA_API_KEY", M);
    let o = sb.print("hi");
    assert_blocked(&sb, &o, "MODA_API_KEY");
    for hidden in ["URLUSER", "URLPASS", "URLPATH", "URLQUERY"] {
        assert!(!o.stderr.contains(hidden), "{hidden}: {}", o.stderr);
    }
}

/// 不重試，也不改用 fallback 模型。
#[test]
fn blocked_request_does_not_trigger_fallback() {
    let sb = Sandbox::anthropic_endpoint().with("MODA_API_KEY", M);
    let o = sb.print_with(&["--fallback-model", "other"], "hi");
    assert_blocked(&sb, &o, "MODA_API_KEY");
}

/// AC-184-21：依來源判斷，不比對網址。
#[test]
fn ac21_same_url_from_an_ommd_setting_is_allowed() {
    let sb = Sandbox::anthropic_endpoint().with("MODA_API_KEY", M);
    let url = sb.stub.url();
    let sb = sb.with("OMMD_BASE_URL", &url);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(M, &o);

    let sb = Sandbox::anthropic_endpoint().with("MODA_API_KEY", M);
    sb.write("home/.ommd/settings.json", &json!({"model": {"name": "moda", "endpoint": sb.stub.url(), "api_key": ""}}));
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(M, &o);
    sb.assert_not_printed(M, &o);
}

/// AC-184-22：其他金鑰來源維持現行行為。
#[test]
fn ac22_other_key_sources_are_unaffected() {
    let env_key = Sandbox::anthropic_endpoint().with("OMMD_API_KEY", O);
    let config_key = Sandbox::anthropic_endpoint();
    config_key.write("home/.ommd/settings.json", &json!({"model": {"name": "moda", "endpoint": "", "api_key": O}}));
    for sb in [env_key, config_key] {
        let o = sb.print("hi");
        assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
        sb.assert_only_key(O, &o);
    }

    let sb = Sandbox::anthropic_endpoint().with("MODA_API_KEY", M).with("ANTHROPIC_API_KEY", A);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(A, &o);
    assert!(!o.stderr.contains(IGNORED), "stderr: {}", o.stderr);
    sb.assert_absent(M, &o);
}

/// AC-184-23：順序較前的 moda 憑證造成報錯時，不改用後面的 `ANTHROPIC_API_KEY`。
#[test]
fn ac23_does_not_fall_back_to_a_later_key() {
    let sb = Sandbox::anthropic_endpoint().with("ANTHROPIC_API_KEY", A);
    sb.store_key(M);
    let o = sb.print("hi");
    assert_blocked(&sb, &o, "ommd auth login");
    sb.assert_absent(A, &o);
}

/// AC-184-24：`--list-models` 與 `setup-token`；既有憑證檔不變。互動模式見 `interactive.rs`。
#[test]
fn ac24_list_models_and_setup_token_are_blocked() {
    for source in SOURCES {
        let sb = with_moda_key(Sandbox::anthropic_endpoint(), source);
        assert_blocked(&sb, &sb.run(&["--list-models"]), source);

        let files = ["home/.ommd/token.json", "home/.ommd/.credentials.json", "home/.ommd/settings.json"];
        let read = || files.map(|f| std::fs::read(sb.path(f)).ok());
        let before = read();
        let typed = "FAKE-D242-TYPED";
        let o = sb.run_with_stdin(&["setup-token"], typed);
        assert_blocked(&sb, &o, "ommd setup-token");
        sb.assert_absent(typed, &o);
        assert_eq!(read(), before, "{source}：憑證檔不得變更");
    }
}

/// 剛輸入的長效憑證也是 moda 金鑰，即使另有可用的 `ANTHROPIC_API_KEY`。
#[test]
fn setup_token_is_blocked_even_when_another_key_is_usable() {
    let sb = Sandbox::anthropic_endpoint().with("ANTHROPIC_API_KEY", A);
    let o = sb.run_with_stdin(&["setup-token"], M);
    assert_blocked(&sb, &o, "ommd setup-token");
    assert!(!sb.path("home/.ommd/token.json").exists());
}

/// AC-184-24：`auth status` 照常；`doctor` 標示此問題。
#[test]
fn ac24_status_works_and_doctor_marks_the_problem() {
    for source in SOURCES {
        let sb = with_moda_key(Sandbox::anthropic_endpoint(), source);
        let o = sb.run(&["auth", "status"]);
        assert_eq!((o.code, sb.stub.hits()), (Some(0), 0), "stderr: {}", o.stderr);
        serde_json::from_str::<Value>(&o.stdout).expect("合法 JSON");
        assert!(!o.stderr.contains("not sending your moda API key"), "stderr: {}", o.stderr);
        sb.assert_absent(M, &o);

        let o = sb.run(&["doctor"]);
        assert_eq!((o.code, sb.stub.hits()), (Some(0), 0), "stderr: {}", o.stderr);
        let line = o.stdout.lines().find(|l| l.contains(&sb.stub.url())).unwrap_or_default();
        assert!(line.contains("ANTHROPIC_BASE_URL") && line.contains(source), "{source} stdout: {}", o.stdout);
        sb.assert_absent(M, &o);
    }
}
