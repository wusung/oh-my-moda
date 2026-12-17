//! 單元測試 for `ommd import` (REQ-068)。
//! 使用獨立的 tempDir 並傳入 home 路徑，避免汙染程序 HOME 與跨測試競態。

use super::*;
use std::env;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

struct Isolated {
    prev_target: Option<String>,
    _target: TempDir,
    pub home: PathBuf,
}

impl Isolated {
    fn new() -> Self {
        let target = TempDir::new().expect("temp target");
        let settings_path = target.path().join("settings.json");
        unsafe {
            env::set_var("OMMD_SETTINGS_FILE", &settings_path);
        }
        let home = TempDir::new().expect("temp home").into_path();
        fs::create_dir_all(&home).unwrap();
        Self {
            prev_target: env::var("OMMD_SETTINGS_FILE").ok(),
            _target: target,
            home,
        }
    }

    fn settings_path(&self) -> PathBuf {
        self._target.path().join("settings.json")
    }
}

impl Drop for Isolated {
    fn drop(&mut self) {
        unsafe {
            match &self.prev_target {
                Some(v) => env::set_var("OMMD_SETTINGS_FILE", v),
                None => env::remove_var("OMMD_SETTINGS_FILE"),
            }
        }
    }
}

fn source_home_dir(iso: &Isolated, source: Source) -> PathBuf {
    iso.home.join(format!(".{}", source.name()))
}

fn write_config(iso: &Isolated, source: Source, content: &str) {
    let dir = source_home_dir(iso, source);
    fs::create_dir_all(&dir).unwrap();
    let path = source.config_file(&iso.home);
    fs::write(&path, content).unwrap();
}

#[test]
fn parse_source_accepts_only_valid_sources() {
    assert_eq!(Source::parse("codex"), Some(Source::Codex));
    assert_eq!(Source::parse("gemini"), Some(Source::Gemini));
    assert_eq!(Source::parse("cursor"), Some(Source::Cursor));
    assert_eq!(Source::parse("foobar"), None);
    assert_eq!(Source::parse("CODEX"), None);
}

#[test]
fn valid_sources_is_non_empty() {
    assert!(!VALID_SOURCES.is_empty());
    for s in VALID_SOURCES {
        assert!(Source::parse(s).is_some());
    }
}

#[test]
fn build_plan_codex_extracts_model_from_toml() {
    let iso = Isolated::new();
    write_config(&iso, Source::Codex, "model = \"gpt-5\"\n");
    let items = build_plan_at(Source::Codex, &iso.home, &iso.settings_path());
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.kind, "model");
    assert_eq!(item.target_key, "model");
    assert_eq!(item.value, Value::String("gpt-5".to_string()));
    assert_eq!(item.source_path, Source::Codex.config_file(&iso.home));
    assert_eq!(item.target_path, iso.settings_path());
}

#[test]
fn build_plan_ignores_unknown_keys() {
    let iso = Isolated::new();
    write_config(
        &iso,
        Source::Gemini,
        r#"{"model": "gpt-5", "unknown_key": "ignored"}"#,
    );
    let items = build_plan_at(Source::Gemini, &iso.home, &iso.settings_path());
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].target_key, "model");
}

#[test]
fn build_plan_skips_invalid_values() {
    let iso = Isolated::new();
    write_config(&iso, Source::Codex, "model = \"\"\n");
    assert!(build_plan_at(Source::Codex, &iso.home, &iso.settings_path()).is_empty());
}

#[test]
fn plan_digest_is_deterministic_and_sensitive() {
    let iso = Isolated::new();
    write_config(&iso, Source::Codex, "model = \"gpt-5\"\n");
    let a = plan_digest(&build_plan_at(Source::Codex, &iso.home, &iso.settings_path()));
    let b = plan_digest(&build_plan_at(Source::Codex, &iso.home, &iso.settings_path()));
    assert_eq!(a, b);
    assert_eq!(a.len(), 64);
    assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));

    write_config(&iso, Source::Codex, "model = \"gpt-5-mini\"\n");
    let c = plan_digest(&build_plan_at(Source::Codex, &iso.home, &iso.settings_path()));
    assert_ne!(a, c);
}

#[test]
fn source_detected_via_config_dir() {
    let iso = Isolated::new();
    fs::create_dir_all(source_home_dir(&iso, Source::Codex)).unwrap();
    assert!(Source::Codex.detected_at(&iso.home));
    assert!(!Source::Gemini.detected_at(&iso.home));
}

#[test]
fn source_not_detected_in_empty_home() {
    let iso = Isolated::new();
    for s in Source::ALL {
        assert!(!s.config_dir_detected(&iso.home));
    }
}

#[test]
fn is_valid_value_rejects_empty_and_oversized() {
    assert!(!is_valid_value(&Value::String("".to_string())));
    let long = "x".repeat(MAX_VALUE_LEN + 1);
    assert!(!is_valid_value(&Value::String(long)));
    assert!(is_valid_value(&Value::String("ok".to_string())));
    assert!(is_valid_value(&Value::from(42)));
    assert!(is_valid_value(&Value::Bool(true)));
    assert!(!is_valid_value(&Value::Null));
}

#[test]
fn apply_plan_writes_new_settings_file() {
    let iso = Isolated::new();
    let items = vec![ImportItem {
        source: Source::Codex,
        kind: "model",
        target_key: "model",
        value: Value::String("gpt-5".to_string()),
        source_path: PathBuf::from("/tmp/codex-config.toml"),
        target_path: iso.settings_path(),
    }];
    let summary = apply_plan(&items, false).unwrap();
    assert_eq!(summary.imported, 1);
    assert!(summary.skipped.is_empty());
    let content = fs::read_to_string(iso.settings_path()).unwrap();
    let parsed: Value = serde_json::from_str(&content).unwrap();
    assert_eq!(parsed["model"], "gpt-5");
}

#[test]
fn apply_plan_skips_existing_key() {
    let iso = Isolated::new();
    fs::write(
        iso.settings_path(),
        r#"{"model": "custom-model"}"#,
    )
    .unwrap();
    let items = vec![ImportItem {
        source: Source::Codex,
        kind: "model",
        target_key: "model",
        value: Value::String("gpt-5".to_string()),
        source_path: PathBuf::from("/tmp/codex-config.toml"),
        target_path: iso.settings_path(),
    }];
    let summary = apply_plan(&items, false).unwrap();
    assert_eq!(summary.imported, 0);
    assert_eq!(summary.skipped, vec![("model", "已存在")]);
    let content = fs::read_to_string(iso.settings_path()).unwrap();
    assert!(content.contains("custom-model"));
    assert!(!content.contains("gpt-5"));
}

#[test]
fn apply_plan_dry_run_writes_nothing() {
    let iso = Isolated::new();
    let items = vec![ImportItem {
        source: Source::Codex,
        kind: "model",
        target_key: "model",
        value: Value::String("gpt-5".to_string()),
        source_path: PathBuf::from("/tmp/codex-config.toml"),
        target_path: iso.settings_path(),
    }];
    let summary = apply_plan(&items, true).unwrap();
    assert_eq!(summary.imported, 1); // 計算本身不受干涉
    assert!(!iso.settings_path().exists()); // NFR-068-01：不寫入任何檔案
}
