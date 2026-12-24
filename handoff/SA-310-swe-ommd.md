# SA-310（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-310（Medium）第一步：`--json-schema` 的值改為 JSON 字串，並移除 prompt 的輸入驗證。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd`（分支 `SA-310-swe-ommd`，已建好）。

## 需求
- `--json-schema` 的值是 JSON 字串；不是合法 JSON、不是物件、不是合法 schema 時，不發出請求，以 exit 1 結束（FR-019-01）。
- 值是存在的檔案時仍讀取檔案，stderr 印一行棄用警告（FR-019-02）。
- prompt 不再以 schema 驗證（FR-019-08 的 `validate_input` 部分）。
- 不做：`StructuredOutput` 工具、重試、`structured_output` 欄位；`validate_output` 維持現狀。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa310_json_schema_argument.rs`
```
//! SA-310 第一步：`--json-schema` 的值是 JSON 字串（FR-019-01、FR-019-02），prompt 不再以 schema 驗證（FR-019-08）。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use serde_json::{json, Value};

/// 執行 `ommd -p "not json" --json-schema <schema>`；回傳退出碼、stderr 與對話請求數。
fn run(sandbox: &Sandbox, schema: &str) -> (Option<i32>, String, usize) {
    let (port, bodies) = start_stub();
    let out = sandbox.command(port).args(["-p", "not json", "--json-schema", schema]).output().expect("spawn ommd");
    let requests = bodies.lock().unwrap().iter().filter(|b| b["messages"].is_array()).count();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), requests)
}

fn accepts_any_answer() -> Value {
    json!({"type": "object", "properties": {"prompt": {"type": "string"}}})
}

#[test]
fn bad_schemas_fail_before_any_request() {
    let sandbox = Sandbox::without_servers();
    for (schema, message) in [
        ("{bad", "Error: --json-schema is not valid JSON: "),
        ("[1,2]", "Error: --json-schema must be a JSON object"),
        (json!({"type": "bogus"}).to_string().as_str(), "Error: --json-schema is not a valid JSON Schema: "),
    ] {
        let (code, stderr, requests) = run(&sandbox, schema);
        assert_eq!(code, Some(1), "{schema}: {stderr}");
        assert!(stderr.contains(message), "{schema}: {stderr}");
        assert_eq!(requests, 0, "{schema}");
    }
}

#[test]
fn json_string_is_accepted_without_a_warning() {
    let sandbox = Sandbox::without_servers();
    let (code, stderr, requests) = run(&sandbox, &accepts_any_answer().to_string());
    assert_eq!(code, Some(0), "{stderr}");
    assert!(requests > 0 && !stderr.contains("--json-schema"), "{stderr}");
}

#[test]
fn prompt_is_not_validated() {
    let sandbox = Sandbox::without_servers();
    let schema = json!({"type": "object", "properties": {"n": {"type": "integer"}}, "required": ["n"]});
    let (_, stderr, requests) = run(&sandbox, &schema.to_string());
    assert!(requests > 0, "prompt 不符 schema 時仍應送出請求：{stderr}");
}

#[test]
fn file_path_still_works_with_a_deprecation_warning() {
    let sandbox = Sandbox::without_servers();
    sandbox.put("proj/schema.json", accepts_any_answer());
    let (code, stderr, requests) = run(&sandbox, "schema.json");
    assert_eq!(code, Some(0), "{stderr}");
    assert!(requests > 0);
    let warnings = stderr.lines().filter(|l| l.contains("--json-schema") && l.contains("deprecated")).count();
    assert_eq!(warnings, 1, "{stderr}");
    sandbox.put("proj/list.json", "[1,2]");
    let (code, stderr, requests) = run(&sandbox, "list.json");
    assert_eq!((code, requests), (Some(1), 0), "{stderr}");
    assert!(stderr.contains("must be a JSON object"), "檔案內容走同一套檢查：{stderr}");
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/json_schema.rs`（5 處，用 Edit）

1. 舊：
```
// REQ-019: `--json-schema <path>` — JSON Schema validation of CLI input/output.
// Loads a JSON Schema file and validates CLI input (before execution) and output
// (before printing). On mismatch the CLI reports `Error: input does not match
// JSON schema` (as machine-parseable JSON on stderr) and exits non-zero.
```
新：
```
// REQ-019: `--json-schema <schema>` — JSON Schema for the final answer.
// The value is a JSON string; a file path is a deprecated alias (FR-019-02).
// The prompt is never validated (FR-019-08). On an output mismatch the CLI exits
// non-zero; the StructuredOutput tool will replace that check (SA-310).
```

2. 舊：
```
/// 載入並編譯 JSON Schema 檔案。
pub fn load_json_schema(path: &Path) -> Result<jsonschema::Validator, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read schema file '{}': {}", path.display(), e))?;
    let schema: Value = serde_json::from_str(&text).map_err(|e| {
        format!("schema file '{}' is not valid JSON: {}", path.display(), e)
    })?;
```
新：
```
/// 解析 `--json-schema` 的值：JSON 字串；不是合法 JSON、但是存在的檔案時改讀檔案（FR-019-02）。
fn parse_argument(arg: &str) -> Result<Value, String> {
    let invalid = |e: serde_json::Error| format!("--json-schema is not valid JSON: {e}");
    let error = match serde_json::from_str(arg) {
        Ok(value) => return Ok(value),
        Err(e) => e,
    };
    if !Path::new(arg).is_file() {
        return Err(invalid(error));
    }
    eprintln!("Warning: passing a file path to --json-schema is deprecated; the next minor release accepts only a JSON string (use $(cat <file>) in double quotes).");
    let text = std::fs::read_to_string(arg)
        .map_err(|e| format!("--json-schema: failed to read '{arg}': {e}"))?;
    serde_json::from_str(&text).map_err(invalid)
}

/// 檢查並編譯 `--json-schema` 的值（FR-019-01）。
pub fn compile_schema(arg: &str) -> Result<jsonschema::Validator, String> {
    let schema = parse_argument(arg)?;
    if !schema.is_object() {
        return Err("--json-schema must be a JSON object".to_string());
    }
```

3. 舊：
```
            None => format!(
                "schema file '{}' is not a valid JSON Schema: {}",
                path.display(),
                e
            ),
```
新：
```
            None => format!("--json-schema is not a valid JSON Schema: {e}"),
```

4. 舊：
```
pub fn load_schema(schema_path: &Option<std::path::PathBuf>) -> Option<jsonschema::Validator> {
    match schema_path {
        Some(path) => match load_json_schema(path) {
```
新：
```
pub fn load_schema(schema: Option<&str>) -> Option<jsonschema::Validator> {
    match schema {
        Some(arg) => match compile_schema(arg) {
```

5. 舊：
```
/// REQ-019 (FR-019-02): 驗證 CLI 輸入文字；無 schema 時略過；失敗則回報 mismatch 並結束。
pub fn validate_input(schema: Option<&jsonschema::Validator>, prompt_text: &str) {
    let Some(schema) = schema else { return };
    if !validate_json_schema(schema, &prompt_value(prompt_text)).is_empty() {
        fail_mismatch();
    }
}
```
新：整行刪除，不留空行。

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（2 處，用 Edit）

1. 舊：
```
json_schema::load_schema(&args.json_schema)
```
新：
```
json_schema::load_schema(args.json_schema.as_deref())
```

2. 舊：
```
        oh_my_moda_cli::json_schema::validate_input(schema.as_ref(), &prompt_text);
```
新：整行刪除，不留空行。

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// JSON Schema file path used to validate CLI input/output (REQ-019).
    #[arg(long, value_name = "PATH")]
    pub(crate) json_schema: Option<std::path::PathBuf>,
```
新：
```
    /// JSON Schema (a JSON string) for the final answer; only works with --print. A file path still works but is deprecated (REQ-019).
    #[arg(long, value_name = "SCHEMA")]
    pub(crate) json_schema: Option<String>,
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/json_schema_remote_ref.rs`（2 處，用 Edit）

1. 舊：
```
    let cwd = tempfile::tempdir().unwrap();
    let path = cwd.path().join("schema.json");
    std::fs::write(&path, schema.to_string()).unwrap();
    let v = oh_my_moda_cli::json_schema::load_json_schema(&path).expect("local $ref compiles");
```
新：
```
    let v = oh_my_moda_cli::json_schema::compile_schema(&schema.to_string()).expect("local $ref compiles");
```

2. 舊：
```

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
```
新：整行刪除，不留空行。

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{^`--json-schema` 啟用 JSON Schema 驗證，對輸入或輸出內容依預先定義的 schema 進行結構驗證。}{`--json-schema <SCHEMA>` 指定回答須符合的 JSON Schema，只在 `-p` 下作用。值是 JSON 字串，不驗證 prompt。值不是合法 JSON、不是物件或不是合法 schema 時，ommd 不發出請求，以 exit 1 結束。檔案路徑仍可使用，但會顯示棄用警告，下一個 minor 版本移除（SA-310）。}; s{^`--json-schema <PATH>` 只解析}{`--json-schema <SCHEMA>` 只解析}; s{--json-schema schema.json$}{"--json-schema ".chr(34).chr(36)."(cat schema.json)".chr(34)}e' /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd diff --stat docs/usage.md`，應為 6 行修改（3 新增、3 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd commit -m 'SA-310: --json-schema 改收 JSON 字串並移除輸入驗證（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-310-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

Commit: c09ebeda02ec4ae5ba0d3f8c8c89f9305ccb4ed8

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd status --short`
（無輸出，工作目錄乾淨）

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd show --stat HEAD`
commit c09ebeda02ec4ae5ba0d3f8c8c89f9305ccb4ed8
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 09:30:52 2026 +0800

    SA-310: --json-schema 改收 JSON 字串並移除輸入驗證（試跑）

 docs/usage.md                                      |  6 +-
 oh-my-moda/crates/oh-my-moda-cli/src/args.rs       |  6 +-
 .../crates/oh-my-moda-cli/src/commands/default.rs  |  3 +-
 .../crates/oh-my-moda-cli/src/json_schema.rs       | 57 +++++++++---------
 .../oh-my-moda-cli/tests/json_schema_remote_ref.rs | 22 +------
 .../tests/sa310_json_schema_argument.rs            | 67 ++++++++++++++++++++++
 6 files changed, 105 insertions(+), 56 deletions(-)

測試：未跑測試


## 退回修正 1
檢查 commit c09ebeda0 發現 `docs/usage.md` 的範例指令在 `--json-schema` 前面多了一個雙引號，照抄會執行失敗。其他 5 個檔案正確。依序用 Bash 逐字執行，每項貼原始輸出。

1. 移除多餘的雙引號。執行：
```
perl -pi -e 's{"--json-schema "}{--json-schema "}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/docs/usage.md
```
2. 執行下列指令：
```
grep -nF 'cat schema.json' /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd/docs/usage.md
```
輸出必須與下一行完全相同；不同就停下來回報，不要提交。
```
1412:ommd -p "..." --json-schema "$(cat schema.json)"
```
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd diff --stat`，應只有 `docs/usage.md`，1 行新增、1 行刪除。
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd commit -am 'SA-310: 修正 usage 範例的引號（試跑）'`
5. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
