//! SA-310（REQ-019）：`-p --json-schema` 以 `StructuredOutput` 工具取得結構化結果。模型為本機 stub。

use crate::d235_support::{read_request, response, tool_results, Call};
use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const SCHEMA: &str = r#"{"type":"object","properties":{"n":{"type":"integer"}},"required":["n"]}"#;
const PREFIX: &str = "toolu_sa310_";
const DONE: &str = "SA310-DONE";
const MISMATCH: &str = "Output does not match required schema";

struct Fixture {
    dir: tempfile::TempDir,
    port: u16,
    /// 帶有工具清單的請求。
    requests: Arc<Mutex<Vec<Value>>>,
}

struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Out {
    /// stdout 最後一行的 JSON。
    #[track_caller]
    fn result(&self) -> Value {
        let line = self.stdout.lines().last().unwrap_or_default();
        serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}\n{}\n{}", self.stdout, self.stderr))
    }
}

fn output(input: Value) -> Option<Call> {
    Some(("StructuredOutput", input))
}

impl Fixture {
    /// 模型依序回覆：`Some` 為工具呼叫，`None` 為文字；用完之後都是文字。
    fn new(script: Vec<Option<Call>>) -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-sa310-").tempdir().unwrap();
        for d in ["home", "proj", "tmp"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        std::fs::write(dir.path().join("managed.json"), "{}").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&requests);
        std::thread::spawn(move || {
            let mut script = script.into_iter().enumerate();
            for mut stream in listener.incoming().flatten() {
                let Some(request) = read_request(&mut stream) else {
                    let _ = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                    continue;
                };
                let call = if request["tools"].as_array().is_some_and(|t| !t.is_empty()) {
                    log.lock().unwrap().push(request);
                    script.next().and_then(|(i, call)| call.map(|c| (i, c)))
                } else {
                    None
                };
                let _ = stream.write_all(&response(call, PREFIX, DONE));
            }
        });
        Self { dir, port, requests }
    }

    fn run(&self, args: &[&str]) -> Out {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.env_clear()
            .args(args)
            .current_dir(self.dir.path().join("proj"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.dir.path().join("home"))
            .env("TMPDIR", self.dir.path().join("tmp"))
            .env("OMMD_TMPDIR", self.dir.path().join("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.dir.path().join("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "sa310-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .stdin(Stdio::null());
        let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(60)).output().unwrap();
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        Out { code: out.status.code(), stdout: text(&out.stdout), stderr: text(&out.stderr) }
    }

    /// `-p go --json-schema SCHEMA --output-format json <more>`。
    fn json(&self, more: &[&str]) -> Out {
        self.run(&[&["-p", "go", "--json-schema", SCHEMA, "--output-format", "json"], more].concat())
    }

    fn requests(&self) -> Vec<Value> {
        self.requests.lock().unwrap().clone()
    }

    fn sessions(&self) -> usize {
        std::fs::read_dir(self.dir.path().join("home/.moda/sessions")).map_or(0, |d| d.count())
    }
}

fn tool(request: &Value) -> Option<&Value> {
    request["tools"].as_array().unwrap().iter().find(|t| t["name"] == "StructuredOutput")
}

/// AC-019-01、03。
#[test]
fn json_result_has_the_structured_output() {
    let f = Fixture::new(vec![output(json!({"n": 1}))]);
    let out = f.json(&[]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    let result = out.result();
    assert_eq!(result["structured_output"], json!({"n": 1}));
    assert_eq!((&result["result"], &result["subtype"], &result["is_error"]), (&json!("{\"n\":1}"), &json!("success"), &json!(false)));
    let requests = f.requests();
    assert_eq!(requests.len(), 2, "交出結果後不再提醒");
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert_eq!(tool(&requests[0]).expect("StructuredOutput 工具")["input_schema"], schema);
    assert_eq!(tool_results(&requests[1], PREFIX), [(false, "Structured output provided successfully".to_string())]);
}

/// AC-019-02。
#[test]
fn text_output_is_the_structured_json() {
    let f = Fixture::new(vec![output(json!({"n": 3}))]);
    let out = f.run(&["-p", "go", "--json-schema", SCHEMA]);
    assert_eq!((out.code, out.stdout.as_str()), (Some(0), "{\"n\":3}\n"), "{}", out.stderr);
}

/// AC-019-04。
#[test]
fn a_mismatch_is_returned_to_the_model() {
    let f = Fixture::new(vec![output(json!({"n": "x"})), output(json!({"n": 2}))]);
    let out = f.json(&[]);
    assert_eq!((out.code, &out.result()["structured_output"]), (Some(0), &json!({"n": 2})), "{}", out.stderr);
    let (is_error, text) = tool_results(&f.requests()[1], PREFIX).remove(0);
    assert!(is_error && text.starts_with(&format!("{MISMATCH}: /n: ")), "{text}");
}

/// AC-019-05；參數相同時也要到第 5 次，不得先被「沒有進展」中止。
#[test]
fn the_fifth_mismatch_stops_the_run() {
    let f = Fixture::new(vec![output(json!({"n": "x"})); 8]);
    let out = f.json(&[]);
    assert_eq!((out.code, f.requests().len()), (Some(1), 5), "{}{}", out.stdout, out.stderr);
    let result = out.result();
    assert_eq!((&result["subtype"], &result["is_error"]), (&json!("error_max_structured_output_retries"), &json!(true)));
    assert_eq!(result["structured_output"], Value::Null);
    let error = result["errors"][0].as_str().unwrap();
    assert!(error.contains("after 5 attempts") && error.contains(MISMATCH), "{error}");

    let f = Fixture::new(vec![output(json!({"n": "x"})); 8]);
    let out = f.run(&["-p", "go", "--json-schema", SCHEMA]);
    assert_eq!((out.code, out.stdout.as_str()), (Some(1), ""));
    assert!(out.stderr.contains("after 5 attempts"), "{}", out.stderr);
}

/// AC-019-06：提醒一次；仍未呼叫時為 `null`。提醒後呼叫就採用。
#[test]
fn the_model_is_reminded_once() {
    let f = Fixture::new(Vec::new());
    let out = f.json(&[]);
    let result = out.result();
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(result.as_object().unwrap().contains_key("structured_output"));
    assert_eq!((&result["structured_output"], &result["result"], &result["num_turns"]), (&Value::Null, &json!(DONE), &json!(2)));
    let requests = f.requests();
    assert_eq!(requests.len(), 2);
    let last = |r: &Value| r["messages"].as_array().unwrap().last().unwrap().to_string();
    assert!(!last(&requests[0]).contains("structured-output-enforce"));
    assert!(last(&requests[1]).contains("[structured-output-enforce] You MUST call the StructuredOutput tool"), "{}", last(&requests[1]));

    let f = Fixture::new(vec![None, output(json!({"n": 4}))]);
    assert_eq!(f.json(&[]).result()["structured_output"], json!({"n": 4}));
}

/// AC-019-07、NFR-019-01：不發請求，也不建立會話。
#[test]
fn a_bad_schema_stops_before_anything_happens() {
    let f = Fixture::new(Vec::new());
    for (schema, reason) in [
        ("{bad", "Error: --json-schema is not valid JSON: "),
        ("[1,2]", "Error: --json-schema must be a JSON object"),
        (r#"{"type":"bogus"}"#, "Error: --json-schema is not a valid JSON Schema: "),
    ] {
        let out = f.run(&["-p", "go", "--json-schema", schema]);
        assert_eq!((out.code, out.stdout.as_str()), (Some(1), ""), "{schema}");
        assert!(out.stderr.contains(reason), "{}", out.stderr);
    }
    assert_eq!((f.requests().len(), f.sessions()), (0, 0));
    f.json(&[]);
    assert!(!f.requests().is_empty() && f.sessions() > 0, "對照：正確的 schema 會發請求並建立會話");
}

/// AC-019-08：過渡期仍接受檔案路徑，印出警告；JSON 字串沒有警告。
#[test]
fn a_schema_file_works_with_a_warning() {
    let f = Fixture::new(vec![output(json!({"n": 1})), None, output(json!({"n": 1}))]);
    std::fs::write(f.dir.path().join("proj/schema.json"), SCHEMA).unwrap();
    let out = f.run(&["-p", "go", "--json-schema", "schema.json"]);
    assert_eq!((out.code, out.stdout.as_str()), (Some(0), "{\"n\":1}\n"), "{}", out.stderr);
    assert_eq!(out.stderr.matches("--json-schema with a file path is deprecated").count(), 1, "{}", out.stderr);
    let inline = f.run(&["-p", "go", "--json-schema", SCHEMA]);
    assert_eq!(inline.stdout, "{\"n\":1}\n");
    assert!(!inline.stderr.contains("deprecated and will be removed"), "{}", inline.stderr);
}

/// AC-019-10：沒有 `--json-schema` 時沒有這個工具與欄位。
#[test]
fn nothing_changes_without_the_flag() {
    let f = Fixture::new(Vec::new());
    let out = f.run(&["-p", "go", "--output-format", "json"]);
    assert_eq!((out.code, &out.result()["result"]), (Some(0), &json!(DONE)), "{}", out.stderr);
    assert!(!out.result().as_object().unwrap().contains_key("structured_output"));
    let requests = f.requests();
    assert_eq!(requests.len(), 1);
    assert!(tool(&requests[0]).is_none());
}

/// FR-019-03：`--tools`、代理的工具清單與 plan 模式都不影響這個工具。
#[test]
fn tool_limits_do_not_apply() {
    let agent = r#"{"reader":{"description":"d","prompt":"p","tools":["Read"]}}"#;
    for more in [&["--tools", "Read"][..], &["--agents", agent, "--agent", "reader"], &["--permission-mode", "plan"]] {
        let f = Fixture::new(vec![output(json!({"n": 5}))]);
        let out = f.json(more);
        assert_eq!((out.code, &out.result()["structured_output"]), (Some(0), &json!({"n": 5})), "{more:?} {}", out.stderr);
        let offered = f.requests()[0]["tools"].as_array().unwrap().len();
        assert!(more[0] != "--tools" || offered == 2, "對照：只剩 Read 與 StructuredOutput，實際 {offered}");
    }
}
