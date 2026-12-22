//! D-045：`--json-schema` 的遠端 `$ref` 明確報錯、非零結束，且不發出任何連線；本地 `$ref` 照常運作。
//! 只用 127.0.0.1 本機 listener 與隔離 HOME／工作目錄。

use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 非阻塞 listener：程式結束後以 accept 是否 WouldBlock 判斷有無連線進來。
fn listener() -> (TcpListener, u16) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    l.set_nonblocking(true).unwrap();
    let port = l.local_addr().unwrap().port();
    (l, port)
}

fn assert_no_connection(l: &TcpListener, what: &str) {
    match l.accept() {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
        Ok((_, addr)) => panic!("{what}: unexpected connection from {addr}"),
        Err(e) => panic!("{what}: accept error {e}"),
    }
}

fn run_print(schema: &serde_json::Value, model_port: u16, prompt: &str) -> Output {
    let home = tempfile::tempdir().unwrap();
    let cwd: TempDir = tempfile::tempdir().unwrap();
    let schema_path = cwd.path().join("schema.json");
    std::fs::write(&schema_path, schema.to_string()).unwrap();
    Command::new(BIN)
        .arg("--json-schema")
        .arg(&schema_path)
        .args(["-p", prompt])
        .current_dir(cwd.path())
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{model_port}"))
        .env("OMMD_API_KEY", "test-dummy")
        .env("OMMD_MODEL", "mock-model")
        .env_remove("OMMD_AUTH_TOKEN")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMD_MANAGED_SETTINGS_FILE")
        .stdin(Stdio::null())
        .output()
        .expect("run ommd")
}

#[test]
fn remote_ref_is_rejected_without_connecting() {
    let (schema_srv, schema_port) = listener();
    let (model_srv, model_port) = listener();
    let url = format!("http://127.0.0.1:{schema_port}/s.json");
    let schema = serde_json::json!({
        "type": "object",
        "properties": { "prompt": { "$ref": url } }
    });
    let out = run_print(&schema, model_port, "hello");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "must exit non-zero; stderr={stderr}");
    assert!(
        stderr.contains(&format!("--json-schema: remote $ref not allowed: {url}")),
        "stderr={stderr}"
    );
    assert_no_connection(&schema_srv, "remote $ref");
    assert_no_connection(&model_srv, "model endpoint");
}

#[test]
fn local_ref_still_validates() {
    let schema = serde_json::json!({
        "type": "object",
        "properties": { "prompt": { "$ref": "#/$defs/text" } },
        "required": ["prompt"],
        "$defs": { "text": { "type": "string" } }
    });
    let cwd = tempfile::tempdir().unwrap();
    let path = cwd.path().join("schema.json");
    std::fs::write(&path, schema.to_string()).unwrap();
    let v = oh_my_moda_cli::json_schema::load_json_schema(&path).expect("local $ref compiles");
    let ok = oh_my_moda_cli::json_schema::prompt_value("hello");
    assert!(oh_my_moda_cli::json_schema::validate_json_schema(&v, &ok).is_empty());
    let bad = serde_json::json!({ "prompt": 1 });
    assert!(!oh_my_moda_cli::json_schema::validate_json_schema(&v, &bad).is_empty());
}

#[test]
fn local_ref_mismatch_is_reported_by_cli() {
    let (model_srv, model_port) = listener();
    let schema = serde_json::json!({
        "type": "object",
        "properties": { "prompt": { "$ref": "#/definitions/num" } },
        "required": ["prompt"],
        "definitions": { "num": { "type": "integer" } }
    });
    let out = run_print(&schema, model_port, "hello");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("input does not match JSON schema"), "stderr={stderr}");
    assert!(!stderr.contains("remote $ref"), "stderr={stderr}");
    assert_no_connection(&model_srv, "model endpoint");
}
