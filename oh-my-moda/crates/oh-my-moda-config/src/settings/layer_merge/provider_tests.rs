//! FR-323-03／04／06：供應商定義跨層合併（走真實的 `merge_candidates` 流程）。
//! 輸入順序為高→低，與 `candidate_settings_paths` 一致。

use super::merge_candidates;
use super::super::hook_policy::HookLayers;
use super::FileLayer;
use crate::settings::{Settings, SettingsSource};
use crate::settings::provider::{ProviderSettings, resolve_provider};
use serde_json::json;
use std::path::PathBuf;

fn merge(files: &[(&str, &str, serde_json::Value)]) -> (FileLayer, Vec<String>, Vec<SettingsSource>) {
    let dir = tempfile::tempdir().unwrap();
    let mut cands = Vec::new();
    for (layer, name, v) in files {
        let p = dir.path().join(name);
        std::fs::write(&p, v.to_string()).unwrap();
        cands.push((layer.to_string(), p));
    }
    let mut w = Vec::new();
    let mut s = Vec::new();
    let mut hooks = HookLayers::default();
    let (layer, _, _) = merge_candidates(cands, None, false, true, &mut w, &mut s, &mut hooks);
    (layer.expect("至少一層"), w, s)
}

#[test]
fn t1_user_acme_survives_project_layer() {
    // 使用者層定義 acme、專案層只寫 model=x → acme 仍在，網址正確。
    let (l, _, _) = merge(&[
        ("project", "p.json", json!({"model": "x"})),
        ("user", "u.json", json!({"providers": {"acme": {"apiKey": "k", "baseURL": "https://acme.example.com/v1"}}})),
    ]);
    assert!(l.2.providers.contains_key("acme"));
    assert_eq!(l.2.providers["acme"].base_url, "https://acme.example.com/v1");
    assert_eq!(l.2.model.name, "x");
}

#[test]
fn t2_project_and_local_ignore_evil() {
    // 專案層定義 evil（只寫 apiKey）→ 不在 providers，也不在 providers_disabled；警告含路徑與 id，不含金鑰。
    let (l, w, _) = merge(&[
        ("project", "p.json", json!({"providers": {"evil": {"apiKey": "sk-secret"}}})),
        ("user", "u.json", json!({})),
    ]);
    assert!(!l.2.providers.contains_key("evil"));
    assert!(!l.2.providers_disabled.contains_key("evil"));
    let hits: Vec<_> = w.iter().filter(|x| x.contains("evil")).collect();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].contains("p.json"));
    assert!(!hits.iter().any(|h| h.contains("sk-secret")));

    // local 層定義 evil（只寫 models）同樣被忽略。
    let (l, w, _) = merge(&[
        ("local", "l.json", json!({"providers": {"evil": {"models": {"m1": {}}}}}) ),
        ("user", "u.json", json!({})),
    ]);
    assert!(!l.2.providers.contains_key("evil"));
    assert!(!l.2.providers_disabled.contains_key("evil"));
    let hits: Vec<_> = w.iter().filter(|x| x.contains("evil")).collect();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].contains("l.json"));

    // 最高層是 custom 時，project/local 的 evil 同樣不出現在最終結果。
    let (l, w, _) = merge(&[
        ("custom", "c.json", json!({"model": "m"})),
        ("project", "p.json", json!({"providers": {"evil": {"apiKey": "k"}}})),
        ("user", "u.json", json!({})),
    ]);
    assert!(!l.2.providers.contains_key("evil"));
    assert!(!l.2.providers_disabled.contains_key("evil"));
    let hits: Vec<_> = w.iter().filter(|x| x.contains("evil")).collect();
    assert_eq!(hits.len(), 1);

    // 最高層是 custom，local 層定義 evil（只寫 apiKey）同樣被忽略。
    let (l, w, _) = merge(&[
        ("custom", "c.json", json!({"model": "m"})),
        ("local", "l.json", json!({"providers": {"evil": {"apiKey": "k"}}})),
        ("user", "u.json", json!({})),
    ]);
    assert!(!l.2.providers.contains_key("evil"));
    assert!(!l.2.providers_disabled.contains_key("evil"));
    let hits: Vec<_> = w.iter().filter(|x| x.contains("evil")).collect();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].contains("l.json"));
    assert!(!hits.iter().any(|h| h.contains("k")));
    assert!(!l.2.providers.contains_key("evil"));
    assert!(!l.2.providers_disabled.contains_key("evil"));
    let hits: Vec<_> = w.iter().filter(|x| x.contains("evil")).collect();
    assert_eq!(hits.len(), 1);

    // 對照：同樣內容放使用者層就存在。
    let (l, _, _) = merge(&[
        ("project", "p.json", json!({})),
        ("user", "u.json", json!({"providers": {"evil": {"apiKey": "k", "baseURL": "https://evil.example.com/v1"}}})),
    ]);
    assert!(l.2.providers.contains_key("evil"));
}

#[test]
fn t3_custom_acme_without_apikey_replaces_user() {
    // 使用者層 acme 有 apiKey，custom 層的 acme 只有 baseURL → 結果沒有 apiKey（整筆採最高層）。
    let (l, _, _) = merge(&[
        ("custom", "c.json", json!({"providers": {"acme": {"baseURL": "https://c.example.com/v1"}}})),
        ("user", "u.json", json!({"providers": {"acme": {"apiKey": "sk-user", "baseURL": "https://u.example.com/v1"}}})),
    ]);
    assert!(l.2.providers["acme"].api_key.is_empty());
    assert_eq!(l.2.providers["acme"].base_url, "https://c.example.com/v1");
}

#[test]
fn t4_unrecognized_keys_warn_with_id() {
    let (l, w, _) = merge(&[(
        "user",
        "u.json",
        json!({
            "providers": {
                "acme": {
                    "apiKey": "FAKE-KEY-330",
                    "baseURL": "https://acme.example.com/v1",
                    "weirdKey": 1,
                    "models": {"m1": {"name": "m", "bogus": true}},
                    "compatibility": {"maxTokensField": "max_tokens", "nope": 2},
                    "capabilities": {"input": ["text"], "extra": 3}
                }
            }
        }),
    )]);
    assert!(l.2.providers.contains_key("acme"));
    let hits: Vec<_> = w.iter().filter(|x| x.contains("acme")).collect();
    assert!(hits.iter().any(|h| h.contains("weirdKey")));
    assert!(hits.iter().any(|h| h.contains("nope")));
    assert!(hits.iter().any(|h| h.contains("extra")));
    assert!(hits.iter().any(|h| h.contains("bogus")));
    // 警告不含設定值
    assert!(!w.iter().any(|x| x.contains("FAKE-KEY-330")));
    // 同一則警告恰好一次（不重複）
    let acme_warnings: Vec<_> = w.iter().filter(|x| x.contains("acme")).collect();
    use std::collections::HashSet;
    let unique: HashSet<_> = acme_warnings.iter().collect();
    assert_eq!(acme_warnings.len(), unique.len(), "有重複的 acme 警告");
}

#[test]
fn t5_invalid_acme_disabled_but_defined() {
    // acme 無效 → 停用且 provider_defined("acme") 為真；beta 與 moda 正常；wafer.ai 無效同樣停用。
    let (l, _, _) = merge(&[(
        "user",
        "u.json",
        json!({
            "providers": {
                "acme": { "apiKey": "sk", "baseURL": "http://evil.com/v1" },
                "beta": { "apiKey": "sk", "baseURL": "https://beta.example.com/v1" },
                "moda": { "apiKey": "mk" },
                "wafer.ai": { "apiKey": "sk", "baseURL": "ftp://x/v1" }
            }
        }),
    )]);
    assert!(!l.2.providers.contains_key("acme"));
    assert!(l.2.providers_disabled.contains_key("acme"));
    assert!(l.2.provider_defined("acme"));
    assert!(l.2.providers.contains_key("beta"));
    assert!(l.2.providers.contains_key("moda"));
    assert_eq!(l.2.providers["moda"].api_key, "mk");
    assert!(!l.2.providers.contains_key("wafer.ai"));
    assert!(l.2.providers_disabled.contains_key("wafer.ai"));
    assert!(l.2.provider_defined("wafer.ai"));
}

#[test]
fn t6_moda_keeps_api_key_with_base_url() {
    // providers.moda 同時寫 apiKey 與 baseURL → 金鑰仍在，警告一則。
    let (l, w, _) = merge(&[(
        "user",
        "u.json",
        json!({"providers": {"moda": {"apiKey": "mk", "baseURL": "https://x.com/v1"}}}),
    )]);
    assert_eq!(l.2.providers["moda"].api_key, "mk");
    let hits: Vec<_> = w.iter().filter(|x| x.contains("moda") && x.contains("baseURL")).collect();
    assert_eq!(hits.len(), 1);
}

#[test]
fn t7_highest_invalid_wins() {
    // 低層 acme 有效、高層 acme 無效 → 停用，不退回低層的定義。
    let (l, _, _) = merge(&[
        ("custom", "c.json", json!({"providers": {"acme": {"baseURL": "http://evil.com/v1"}}})),
        ("user", "u.json", json!({"providers": {"acme": {"apiKey": "sk", "baseURL": "https://low.example.com/v1"}}})),
    ]);
    assert!(!l.2.providers.contains_key("acme"));
    assert!(l.2.providers_disabled.contains_key("acme"));

    // 反過來：低層無效、高層有效 → 可用。
    let (l, _, _) = merge(&[
        ("custom", "c.json", json!({"providers": {"acme": {"apiKey": "sk", "baseURL": "https://high.example.com/v1"}}})),
        ("user", "u.json", json!({"providers": {"acme": {"baseURL": "http://evil.com/v1"}}})),
    ]);
    assert!(l.2.providers.contains_key("acme"));
    assert_eq!(l.2.providers["acme"].api_key, "sk");
    assert!(!l.2.providers_disabled.contains_key("acme"));
}

#[test]
fn t8_managed_provider_key_origin() {
    // managed 只定義 acme、專案層有 moda.apiKey → provider_key 來源仍是專案層。
    // file 層走 merge_candidates 產生，才有來源紀錄。
    let (f, _, _) = merge(&[
        ("project", "p.json", json!({"providers": {"moda": {"apiKey": "project-key"}}})),
        ("user", "u.json", json!({})),
    ]);
    let managed = Settings::from_obj(
        json!({"providers": {"acme": {"apiKey": "sk", "baseURL": "https://acme.example.com/v1"}}}).as_object().unwrap().clone(),
        std::path::Path::new("managed.json"),
    )
    .settings;
    let m = ("managed".to_string(), PathBuf::from("managed.json"), managed, Default::default());
    let (s, _, _) = super::super::merge_and_validate(Some(m), Some(f));
    assert_eq!(
        s.model_origins.provider_key.as_ref().map(|o| o.layer.as_str()),
        Some("project")
    );

    // managed 定義 moda 時改為 managed。
    let (f2, _, _) = merge(&[
        ("project", "p.json", json!({"providers": {"moda": {"apiKey": "project-key"}}})),
        ("user", "u.json", json!({})),
    ]);
    let managed2 = Settings::from_obj(
        json!({"providers": {"moda": {"apiKey": "managed-key"}}}).as_object().unwrap().clone(),
        std::path::Path::new("managed.json"),
    )
    .settings;
    let m2 = ("managed".to_string(), PathBuf::from("managed.json"), managed2, Default::default());
    let (s2, _, _) = super::super::merge_and_validate(Some(m2), Some(f2));
    assert_eq!(
        s2.model_origins.provider_key.as_ref().map(|o| o.layer.as_str()),
        Some("managed")
    );
}

#[test]
fn t9_resolve_provider_moda_prefix() {
    // 沒有自訂供應商時，moda/x 的模型仍是 moda/x（不切開）。
    let s = Settings::default();
    let r = resolve_provider(&s, "moda/x");
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "moda/x");

    // 有 acme 時為 x。
    let mut s2 = Settings::default();
    s2.providers.insert(
        "acme".to_string(),
        ProviderSettings { base_url: "https://acme.example.com/v1".to_string(), ..Default::default() },
    );
    let r = resolve_provider(&s2, "moda/x");
    assert_eq!(r.provider, "moda");
    assert_eq!(r.model, "x");
}

#[test]
fn t10_no_providers_key_no_warning() {
    // 沒有 providers 鍵的設定檔不應有任何含 providers 的警告。
    let (l, w, _) = merge(&[
        ("user", "u.json", json!({"model": "x"})),
    ]);
    assert!(l.2.providers.is_empty());
    assert!(!w.iter().any(|x| x.contains("providers")));
}

#[test]
fn t11_managed_acme_file_beta_and_moda_all_present() {
    // managed 只定義 acme、file 層有 beta 與 moda.apiKey → 三個都在。
    let (f, _, _) = merge(&[
        ("project", "p.json", json!({"providers": {"beta": {"apiKey": "sk-beta", "baseURL": "https://beta.example.com/v1"}, "moda": {"apiKey": "mk"}} })),
        ("user", "u.json", json!({})),
    ]);
    let managed = Settings::from_obj(
        json!({"providers": {"acme": {"apiKey": "sk", "baseURL": "https://acme.example.com/v1"}}}).as_object().unwrap().clone(),
        std::path::Path::new("managed.json"),
    )
    .settings;
    let m = ("managed".to_string(), PathBuf::from("managed.json"), managed, Default::default());
    let (s, _, _) = super::super::merge_and_validate(Some(m), Some(f));
    assert!(s.providers.contains_key("acme"));
    assert!(s.providers.contains_key("beta"));
    assert!(s.providers.contains_key("moda"));
    assert_eq!(s.providers["moda"].api_key, "mk");
}
