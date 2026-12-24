//! FR-184-08：`ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN` 只送往 Anthropic 的端點或 `ANTHROPIC_BASE_URL`。

use crate::support::{count, Sandbox, Stub, A, A_TOKEN, CALL_BASH, IGNORED, LEGACY_WARNING, M, O};
use serde_json::{json, Value};

const KEY: (&str, &str) = ("ANTHROPIC_API_KEY", A);
const TOKEN: (&str, &str) = ("ANTHROPIC_AUTH_TOKEN", A_TOKEN);

fn hint(vars: &str) -> String {
    format!(
        "warning: 已忽略 {vars}：模型端點 127.0.0.1 不是 Anthropic 的端點，也不是由 ANTHROPIC_BASE_URL 設定。\
         請改用 OMMD_API_KEY，或執行 ommd auth login。\n"
    )
}

/// AC-184-09：端點由 `OMMD_BASE_URL` 或 `model.endpoint` 指定，只有 `ANTHROPIC_*` 金鑰。
#[test]
fn ac09_ignored_with_one_hint_and_missing_key_error() {
    let cases: [(&[(&str, &str)], &str); 3] = [
        (&[KEY], "ANTHROPIC_API_KEY"),
        (&[TOKEN], "ANTHROPIC_AUTH_TOKEN"),
        (&[KEY, TOKEN], "ANTHROPIC_AUTH_TOKEN、ANTHROPIC_API_KEY"),
    ];
    for from_settings in [false, true] {
        for (vars, names) in cases {
            let mut sb = if from_settings { Sandbox::new() } else { Sandbox::ommd_endpoint() };
            if from_settings {
                let model = json!({"name": "moda", "endpoint": sb.stub.url(), "api_key": ""});
                sb.write("home/.ommd/settings.json", &json!({"model": model}));
            }
            for (k, v) in vars {
                sb = sb.with(k, v);
            }
            let o = sb.print("hi");
            assert_eq!((o.code, sb.stub.hits()), (Some(1), 0), "{names} stderr: {}", o.stderr);
            assert!(o.stderr.contains("no API key configured"), "{names} stderr: {}", o.stderr);
            assert!(o.stderr.contains(&hint(names)), "{names} stderr: {}", o.stderr);
            assert_eq!(count(&o.stderr, IGNORED), 1, "{names} stderr: {}", o.stderr);
            assert!(!o.stderr.contains(LEGACY_WARNING), "被忽略的變數不得觸發後備警告：{}", o.stderr);
            sb.assert_absent(A, &o);
            sb.assert_absent(A_TOKEN, &o);
        }
    }
}

/// AC-184-10（`-p`）：改用後面的 `MODA_API_KEY`。互動模式見 `interactive.rs`，子代理見 `request_paths.rs`。
#[test]
fn ac10_falls_through_to_moda_key() {
    let sb = Sandbox::ommd_endpoint().with(KEY.0, A).with("MODA_API_KEY", M);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(M, &o);
    assert_eq!(count(&o.stderr, IGNORED), 1, "stderr: {}", o.stderr);
    sb.assert_absent(A, &o);
    sb.assert_not_printed(M, &o);
}

/// 忽略後也可以使用 `setup-token` 的憑證。
#[test]
fn falls_through_to_setup_token() {
    let sb = Sandbox::ommd_endpoint().with(KEY.0, A);
    sb.setup_token(M);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(M, &o);
    assert_eq!(count(&o.stderr, IGNORED), 1, "stderr: {}", o.stderr);
    sb.assert_absent(A, &o);
}

/// AC-184-11：`OMMD_API_KEY` 優先於 `ANTHROPIC_AUTH_TOKEN`，不論端點來自哪個變數。
#[test]
fn ac11_ommd_api_key_beats_anthropic_auth_token() {
    for sb in [Sandbox::ommd_endpoint(), Sandbox::anthropic_endpoint()] {
        let sb = sb.with(TOKEN.0, A_TOKEN).with("OMMD_API_KEY", O);
        let o = sb.print("hi");
        assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
        sb.assert_only_key(O, &o);
        assert!(!o.stderr.contains(IGNORED), "前面已有金鑰時不提示：{}", o.stderr);
        sb.assert_absent(A_TOKEN, &o);
    }
}

/// NFR-184-01：寫在 `~/.claude/settings.json` `env` 的新名，也優先於 shell 的舊名。
#[test]
fn new_name_in_claude_env_beats_legacy_name_in_shell() {
    let sb = Sandbox::anthropic_endpoint().with(TOKEN.0, A_TOKEN);
    sb.claude_env(json!({"OMMD_API_KEY": O}));
    let o = sb.print("hi");
    sb.assert_only_key(O, &o);
    sb.assert_absent(A_TOKEN, &o);

    // 端點也一樣：新名在設定檔、舊名在 shell，採用新名，舊名的金鑰因此忽略。
    let sb = Sandbox::new();
    let other = Stub::start(sb.path("other.env"));
    let sb = sb.with("ANTHROPIC_BASE_URL", &other.url()).with(KEY.0, A).with("MODA_API_KEY", M);
    sb.claude_env(json!({"OMMD_BASE_URL": sb.stub.url()}));
    let o = sb.print("hi");
    sb.assert_only_key(M, &o);
    assert_eq!(other.hits(), 0);
    sb.assert_absent(A, &o);
}

/// AC-184-12：端點與金鑰都來自 `ANTHROPIC_*` 時照舊使用，`auth status` 顯示實際變數名。
#[test]
fn ac12_anthropic_endpoint_keeps_working() {
    for (var, value) in [KEY, TOKEN] {
        let sb = Sandbox::anthropic_endpoint().with(var, value);
        let o = sb.print("hi");
        assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
        sb.assert_only_key(value, &o);
        assert!(!o.stderr.contains(IGNORED), "stderr: {}", o.stderr);
        assert_eq!(count(&o.stderr, LEGACY_WARNING), 1, "stderr: {}", o.stderr);
        sb.assert_not_printed(value, &o);

        let o = sb.run(&["auth", "status"]);
        let status: Value = serde_json::from_str(&o.stdout).expect("合法 JSON");
        assert_eq!((status["loggedIn"].as_bool(), status["source"].as_str()), (Some(true), Some(&*format!("env:{var}"))));
        sb.assert_not_printed(value, &o);
    }
}

/// AC-184-13：設了 `ANTHROPIC_BASE_URL`，但實際端點是 `OMMD_BASE_URL`。
#[test]
fn ac13_anthropic_base_url_that_is_not_used_does_not_count() {
    let sb = Sandbox::ommd_endpoint().with(KEY.0, A);
    let other = Stub::start(sb.path("other.env"));
    let sb = sb.with("ANTHROPIC_BASE_URL", &other.url());
    let o = sb.print("hi");
    assert_eq!((o.code, sb.stub.hits(), other.hits()), (Some(1), 0, 0), "stderr: {}", o.stderr);
    sb.assert_absent(A, &o);
}

/// AC-184-14：值寫在 `~/.claude/settings.json` 的 `env`，判斷方式相同。
#[test]
fn ac14_claude_settings_env_follows_the_same_rule() {
    let sb = Sandbox::ommd_endpoint();
    sb.claude_env(json!({"ANTHROPIC_API_KEY": A}));
    let o = sb.print("hi");
    assert_eq!((o.code, sb.stub.hits()), (Some(1), 0), "stderr: {}", o.stderr);
    assert_eq!(count(&o.stderr, IGNORED), 1, "stderr: {}", o.stderr);
    sb.assert_absent(A, &o);

    let sb = sb.without("OMMD_BASE_URL");
    sb.claude_env(json!({"ANTHROPIC_API_KEY": A, "ANTHROPIC_BASE_URL": sb.stub.url()}));
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    sb.assert_only_key(A, &o);
    sb.assert_not_printed(A, &o);
}

/// AC-184-16：被忽略時不算已登入；`doctor` 不顯示已有金鑰。
#[test]
fn ac16_status_and_doctor_do_not_report_an_ignored_key() {
    let sb = Sandbox::ommd_endpoint().with(KEY.0, A).with(TOKEN.0, A_TOKEN);
    let o = sb.run(&["auth", "status"]);
    let status: Value = serde_json::from_str(&o.stdout).expect("合法 JSON");
    assert_eq!(o.code, Some(0));
    assert_eq!((status["loggedIn"].as_bool(), status["source"].as_str()), (Some(false), Some("none")));
    assert_eq!(count(&o.stderr, IGNORED), 1, "stderr: {}", o.stderr);
    sb.assert_absent(A, &o);

    let text = sb.run(&["auth", "status", "--text"]);
    assert!(text.stdout.contains("Logged in: false"), "{}", text.stdout);

    let o = sb.run(&["doctor"]);
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    assert!(!o.stdout.contains("ANTHROPIC_") && !o.stdout.contains("env:"), "stdout: {}", o.stdout);
    sb.assert_absent(A, &o);
    sb.assert_absent(A_TOKEN, &o);
}

/// AC-184-17：不論採用或忽略，Bash 的環境都沒有這兩個變數。
/// AC-09 的環境沒有可用的金鑰，模型無法呼叫 Bash，因此另設 `MODA_API_KEY`。
#[test]
fn ac17_bash_does_not_inherit_the_variables() {
    let ignored = Sandbox::ommd_endpoint().with("MODA_API_KEY", M);
    let used = Sandbox::anthropic_endpoint();
    for sb in [ignored, used] {
        let sb = sb.with(KEY.0, A).with(TOKEN.0, A_TOKEN).with("D242_CONTROL", "present");
        let o = sb.print_with(&["--allowed-tools", "Bash"], CALL_BASH);
        assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
        let env = std::fs::read(sb.path("bash.env")).expect("Bash 已執行");
        let names: Vec<String> = env
            .split(|b| *b == 0)
            .filter_map(|e| String::from_utf8_lossy(e).split_once('=').map(|(k, _)| k.to_string()))
            .collect();
        assert!(names.iter().any(|n| n == "D242_CONTROL"), "對照組：{names:?}");
        for var in [KEY.0, TOKEN.0, "MODA_API_KEY"] {
            assert!(!names.iter().any(|n| n == var), "{var} 仍在子程序環境");
        }
    }
}
