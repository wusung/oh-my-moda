//! D-146：較高層的 `model` 是字串時只換模型名稱，使用者層的端點與金鑰保留；REQ-292 的限制不變。
//! 沙箱、假金鑰與本機 stub 沿用 D-113；stub 是 `endpoint.test` 的 HTTP proxy，不對外連線。
#![cfg(unix)]

use crate::d113_endpoint_trust::support::{model_json, Sandbox, ENDPOINT, KEY};

const STRING: &str = r#"{"model": "x"}"#;

/// 使用者層是物件，`file` 是字串：請求送往使用者的端點，帶使用者的金鑰，模型是 `x`。
#[track_caller]
fn assert_only_name_changes(sb: &Sandbox, file: &str, content: &str, args: &[&str]) {
    sb.write("home/.ommd/settings.json", &model_json(ENDPOINT, KEY));
    sb.write(file, content);
    let o = sb.run(args);
    sb.assert_sent(&o, KEY);
    let requests = sb.requests();
    assert!(requests.contains("POST http://endpoint.test/") && requests.contains(r#""model":"x""#), "{requests}");
}

#[test]
fn a_project_string() {
    assert_only_name_changes(&Sandbox::new(), "proj/.claude/settings.json", STRING, &["-p", "hi"]);
}

#[test]
fn b_local_string() {
    assert_only_name_changes(&Sandbox::new(), "proj/.claude/settings.local.json", STRING, &["-p", "hi"]);
}

#[test]
fn c_settings_flag_string() {
    assert_only_name_changes(&Sandbox::new(), "proj/ci.json", STRING, &["--settings", "ci.json", "-p", "hi"]);
}

/// 端點由未信任的專案檔提供，local 的字串不會讓使用者的金鑰送出去。
#[test]
fn d_untrusted_project_endpoint_is_still_blocked() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("home/.ommd/settings.json", &model_json("http://user-endpoint.test", KEY));
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb.write("proj/.claude/settings.local.json", STRING);
    let o = sb.run(&["-p", "hi"]);
    sb.assert_blocked(&o, "proj/ommd.json");
}

/// 別名仍以字串寫法展開。
#[test]
fn e_alias_is_resolved() {
    let mut sb = Sandbox::new();
    sb.env("OMMD_DEFAULT_OPUS_MODEL", "x");
    assert_only_name_changes(&sb, "proj/.claude/settings.json", r#"{"model": "opus"}"#, &["-p", "hi"]);
}
