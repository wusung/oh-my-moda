//! D-100：經 `Settings::load_with_report` 讀真實檔案，驗證 managed `model` 物件與 file 層合併。
//! 會改行程環境變數與 cwd，本檔只放一個測試（各整合測試檔是獨立行程）。
use oh_my_moda_config::settings::Settings;
use serde_json::{json, Value};

#[test]
fn managed_model_object_merges_without_leaking_key() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let (managed, custom) = (dir.path().join("managed.json"), dir.path().join("custom.json"));
    let user = dir.path().join(".ommd/settings.json");
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    // SAFETY：子行程只執行這一個測試，設定時沒有其他執行緒讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", dir.path());
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed);
        std::env::set_var("OMMD_SETTINGS_FILE", &custom);
    }
    std::env::set_current_dir(dir.path()).unwrap();

    let load = |m: Value, f: Value| {
        std::fs::write(&managed, json!({ "model": m }).to_string()).unwrap();
        std::fs::write(&custom, json!({ "model": f }).to_string()).unwrap();
        let m = Settings::load_with_report(false).settings.model;
        (m.name, m.endpoint, m.api_key)
    };
    let expect = |n: &str, e: &str, k: &str| (n.to_string(), e.to_string(), k.to_string());
    let file = json!({"name": "f", "endpoint": "https://file.example", "api_key": "fake-file"});

    // AC1：managed 金鑰不得搭配 file 層 endpoint（未給與空字串）。
    let key_only = expect("x", "", "fake-managed");
    assert_eq!(load(json!({"name": "x", "api_key": "fake-managed"}), file.clone()), key_only);
    assert_eq!(load(json!({"name": "x", "endpoint": "", "api_key": "fake-managed"}), file.clone()), key_only);
    // AC2：只給 name。
    assert_eq!(load(json!({"name": "x"}), file.clone()), expect("x", "https://file.example", "fake-file"));
    // AC3：endpoint 與 api_key 都給。
    let both = json!({"name": "x", "endpoint": "https://managed.example", "api_key": "fake-managed"});
    assert_eq!(load(both, file.clone()), expect("x", "https://managed.example", "fake-managed"));

    // 欄位可省略只適用 managed：file 層只給 endpoint 仍視為無效，不得與使用者層金鑰拼接。
    std::fs::write(&user, json!({ "model": file }).to_string()).unwrap();
    let got = load(Value::Null, json!({"endpoint": "https://project.example"}));
    assert_eq!(got, expect("f", "https://file.example", "fake-file"));
}
