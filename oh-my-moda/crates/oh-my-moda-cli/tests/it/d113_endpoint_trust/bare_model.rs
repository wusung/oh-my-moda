//! D-146：較高層以 `{"model":"<名稱>"}` 字串設定模型時，保留較低層物件的 endpoint 與金鑰；
//! 端點來自未信任的專案檔時，使用者金鑰不得外送。

use super::support::{model_json, Sandbox, ENDPOINT, KEY};

/// 較高層（project／local／`--settings`）以字串只設模型名稱：名稱取較高層，endpoint 與 api_key
/// 仍來自使用者層物件，且使用者金鑰會正常送出。
#[test]
fn string_model_keeps_lower_endpoint_and_key() {
    let cases: [(&str, &[&str]); 3] = [
        ("proj/ommd.json", &["-p", "hi"]),
        ("proj/.claude/settings.local.json", &["-p", "hi"]),
        ("proj/ci.json", &["-p", "hi", "--settings", "ci.json"]),
    ];
    for (layer_file, args) in cases {
        let sb = Sandbox::new();
        sb.write("home/.ommd/settings.json", &model_json(ENDPOINT, KEY));
        sb.write(layer_file, r#"{"model":"proj-model"}"#);
        let o = sb.run(args);
        sb.assert_sent(&o, KEY);
        assert!(
            sb.requests().contains(r#""model":"proj-model""#),
            "{layer_file}: {}",
            sb.requests()
        );
    }
}

/// 端點來自未信任的專案檔（proj/ommd.json），使用者金鑰在憑證庫中，不得外送。
#[test]
fn untrusted_project_endpoint_does_not_get_user_key() {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb.write("proj/.claude/settings.local.json", r#"{"model":"x"}"#);
    let o = sb.run(&["-p", "hi"]);
    sb.assert_blocked(&o, "proj/ommd.json");
}
