# SA-332-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-332（sa，Medium）第二步：模型請求的自訂標頭（REQ-303 A 節，FR-303-01～05、07）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd`（分支 `SA-332-2-swe-ommd`，已建好）。

## 需求
- 讀取 `OMMD_CUSTOM_HEADERS`，未設時改用 `ANTHROPIC_CUSTOM_HEADERS`（警告一次）。每行 `名稱: 值`，以第一個冒號切分，同名以最後一個為準。
- 加在所有送往模型端點的請求；其他連線不加。
- ommd 已用 `Authorization` 送憑證時保留原值，其他同名標頭以自訂值取代；`Content-Length`、`Transfer-Encoding`、`Connection` 忽略。
- 內容無效時不送請求，exit 1；訊息與記錄不含名稱與值。
- 不做：設定檔 `env` 的來源與信任（FR-303-06，等 SA-320）、B 節逾時（第一步已試跑）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 15 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/custom_headers.rs`
```
//! 模型請求的自訂標頭（REQ-303 A 節；SA-332）。
//!
//! 只加在送往模型端點的請求：每個請求送出前呼叫 [`apply`]。
//! 標頭的值可能是憑證，錯誤訊息與記錄只寫第幾個標頭，不寫名稱與值。

use reqwest::RequestBuilder;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use std::sync::OnceLock;

static INSTALLED: OnceLock<Result<HeaderMap, InvalidHeader>> = OnceLock::new();

/// 不能作為 HTTP 標頭的內容；不可重試。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidHeader {
    variable: String,
    /// `name` 或 `value`。
    part: &'static str,
    /// 同名合併後的第幾個（從 1 起算）與總數。
    index: usize,
    total: usize,
    /// 第一個不允許的字元位置（從 1 起算）；名稱是空字串時為 None。
    position: Option<usize>,
}

impl std::fmt::Display for InvalidHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { variable, part, index, total, position } = self;
        write!(f, "invalid {variable}: the {part} of header {index} of {total} ")?;
        match position {
            Some(n) => write!(f, "has a character that is not allowed at position {n}")?,
            None => write!(f, "is empty")?,
        }
        write!(f, "; request not sent, fix the environment variable")
    }
}

impl std::error::Error for InvalidHeader {}

/// 設定本行程的自訂標頭（只有第一次有效）；`variable` 為實際採用的變數名稱。
/// 回傳沒有冒號而忽略的行號。內容無效時，由 [`apply`] 在送出請求前報錯。
pub fn install(variable: &str, text: &str) -> Vec<usize> {
    let (entries, skipped) = split(text);
    let _ = INSTALLED.set(to_map(variable, &entries));
    skipped
}

/// 加上自訂標頭；沒有設定時原樣回傳。
pub fn apply(request: RequestBuilder) -> Result<RequestBuilder, anyhow::Error> {
    match INSTALLED.get() {
        None => Ok(request),
        Some(Err(invalid)) => Err(anyhow::Error::new(invalid.clone())),
        Some(Ok(custom)) => merge(request, custom),
    }
}

/// 同名時以自訂值取代；請求已有 `Authorization` 時保留原本的憑證（FR-303-04）。
fn merge(request: RequestBuilder, custom: &HeaderMap) -> Result<RequestBuilder, anyhow::Error> {
    let (client, request) = request.build_split();
    let mut request = request.map_err(|e| anyhow::anyhow!("failed to build the model request: {}", e.without_url()))?;
    let headers = request.headers_mut();
    let has_own = headers.contains_key(AUTHORIZATION);
    for (name, value) in custom {
        if !(has_own && *name == AUTHORIZATION) {
            headers.insert(name.clone(), value.clone());
        }
    }
    Ok(RequestBuilder::from_parts(client, request))
}

/// 每行以第一個冒號切分；同名以最後一個為準。回傳（小寫名稱, 值）與沒有冒號的行號。
fn split(text: &str) -> (Vec<(String, String)>, Vec<usize>) {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut skipped = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            skipped.push(i + 1);
            continue;
        };
        let (name, value) = (name.trim().to_ascii_lowercase(), value.trim().to_string());
        // 由 HTTP client 控制，不接受自訂值。
        if matches!(name.as_str(), "connection" | "content-length" | "transfer-encoding") {
            continue;
        }
        match entries.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = value,
            None => entries.push((name, value)),
        }
    }
    (entries, skipped)
}

fn to_map(variable: &str, entries: &[(String, String)]) -> Result<HeaderMap, InvalidHeader> {
    let mut map = HeaderMap::new();
    for (i, (name, value)) in entries.iter().enumerate() {
        let invalid = |part: &'static str, position: Option<usize>| InvalidHeader {
            variable: variable.to_string(),
            part,
            index: i + 1,
            total: entries.len(),
            position: position.map(|p| p + 1),
        };
        let header = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| invalid("name", name.chars().position(|c| !is_name_char(c))))?;
        let mut content = HeaderValue::from_str(value)
            .map_err(|_| invalid("value", value.chars().position(|c| !is_value_char(c))))?;
        content.set_sensitive(true);
        map.insert(header, content);
    }
    Ok(map)
}

/// HTTP 標頭名稱可用的字元（RFC 9110 token）。
fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c)
}

fn is_value_char(c: char) -> bool {
    c == char::from(9) || (' '..='~').contains(&c)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/custom_headers/tests.rs`
```
use super::*;

fn parsed(lines: &[&str]) -> Result<HeaderMap, InvalidHeader> {
    let newline = char::from(10).to_string();
    to_map("OMMD_CUSTOM_HEADERS", &split(&lines.join(&newline)).0)
}

fn request() -> RequestBuilder {
    crate::tls::model_client().get("http://127.0.0.1:9/v1/models")
}

fn values(request: RequestBuilder, name: &str) -> Vec<String> {
    let request = request.build().unwrap();
    request.headers().get_all(name).iter().map(|v| v.to_str().unwrap().to_string()).collect()
}

/// H1、H4、H5。
#[test]
fn lines_are_split_at_the_first_colon_and_the_last_value_wins() {
    let map = parsed(&["X-One: 1", "", "  X-Two :  a: b ", "no colon", "x-one: 2", "Content-Length: 3"]).unwrap();
    assert_eq!(map.len(), 2);
    assert_eq!(map["x-one"], "2");
    assert_eq!(map["x-two"], "a: b");
    let newline = char::from(10).to_string();
    assert_eq!(split(&["X-One: 1", "", "no colon"].join(&newline)).1, [3]);
}

/// H6、H7：指出第幾個與位置，不含名稱與值。
#[test]
fn invalid_content_is_reported_without_the_name_or_value() {
    let message = |lines: &[&str]| parsed(lines).unwrap_err().to_string();
    let value = message(&["X-One: 1", "X-Two: ab“c"]);
    assert!(value.contains("OMMD_CUSTOM_HEADERS: the value of header 2 of 2 ") && value.contains("position 3"), "{value}");
    assert!(!value.contains("X-Two") && !value.contains("x-two") && !value.contains("ab"), "{value}");
    let name = message(&["X Bad: 1"]);
    assert!(name.contains("the name of header 1 of 1 ") && name.contains("position 2"), "{name}");
    assert!(message(&[": 1"]).contains("the name of header 1 of 1 is empty"));
}

/// H2、H3、H9、H10：已有的 `Authorization` 保留，其他同名標頭被取代，每個名稱只有一個。
#[test]
fn own_authorization_is_kept_and_other_headers_are_replaced() {
    let custom = parsed(&["Authorization: Bearer Z", "x-api-key: K", "anthropic-version: 1999-01-01"]).unwrap();
    let bearer = || merge(request().header("Authorization", "Bearer own"), &custom).unwrap();
    assert_eq!(values(bearer(), "authorization"), ["Bearer own"]);
    assert_eq!(values(bearer(), "x-api-key"), ["K"]);
    let key = || merge(request().header("x-api-key", "own").header("anthropic-version", "2023-06-01"), &custom).unwrap();
    assert_eq!(values(key(), "authorization"), ["Bearer Z"]);
    assert_eq!(values(key(), "x-api-key"), ["K"]);
    assert_eq!(values(key(), "anthropic-version"), ["1999-01-01"]);
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup/custom_headers.rs`
```
//! 模型請求自訂標頭的啟動設定（REQ-303 FR-303-01、02；SA-332）。

use oh_my_moda_config::env::{legacy_names, lookup_env};

const NAME: &str = "OMMD_CUSTOM_HEADERS";

/// 讀取 `OMMD_CUSTOM_HEADERS`（未設時用 `ANTHROPIC_CUSTOM_HEADERS`）並交給模型 client。
/// 內容無效時不在這裡結束：不呼叫模型的指令不受影響，送出模型請求前才報錯。
pub(crate) fn apply() {
    let Some(text) = lookup_env(NAME) else { return };
    let has_new_name = std::env::var(NAME).is_ok_and(|v| !v.is_empty());
    let legacy = legacy_names(NAME).first().copied();
    let used = legacy.filter(|_| !has_new_name).unwrap_or(NAME);
    for line in oh_my_moda_model::custom_headers::install(used, &text) {
        oh_my_moda_config::debug::log("model", format!("{used}: line {line} ignored, it has no colon"));
    }
}
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa332_custom_headers.rs`
```
//! SA-332（REQ-303 AC-303-01～04、06、07）：模型請求的自訂標頭。隔離 HOME、假金鑰、本機 stub。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

use support::{LEGACY_WARNING, O, Sandbox, count};

const NEW: &str = "OMMD_CUSTOM_HEADERS";
const OLD: &str = "ANTHROPIC_CUSTOM_HEADERS";

fn sandbox(variable: &str, lines: &[&str]) -> Sandbox {
    let newline = char::from(10).to_string();
    Sandbox::ommd_endpoint().with("OMMD_API_KEY", O).with(variable, &lines.join(&newline))
}

/// 請求中 `name` 標頭的所有值。
fn header(request: &str, name: &str) -> Vec<String> {
    let head = request.lines().skip(1).take_while(|l| !l.is_empty());
    let pairs = head.filter_map(|l| l.split_once(':'));
    pairs.filter(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()).collect()
}

/// 每條送往模型端點的路徑都有自訂標頭，而且沒有重複。
#[test]
fn every_model_request_carries_the_headers() {
    let lines = [
        "X-One: 1", "X-Two: a: b", "no colon", "", " x-one : 2 ",
        "authorization: Bearer Z", "x-api-key: K", "Host: evil", "Content-Length: 3",
    ];
    let cases: [&[&str]; 5] = [
        &["-p", "hi"],
        &["--list-models"],
        &["--model", "other", "-p", "hi"],
        &["--file", "file_abc:out.txt", "-p", "hi"],
        &["agent-prompt", "general-purpose", "hi"],
    ];
    for args in cases {
        let sb = sandbox(NEW, &lines);
        let o = sb.run(args);
        assert_eq!(o.code, Some(0), "{args:?}: {}", o.stderr);
        let requests = sb.stub.requests();
        assert!(!requests.is_empty(), "{args:?}");
        for r in &requests {
            assert_eq!(header(r, "x-one"), ["2"], "{r}");
            assert_eq!(header(r, "x-two"), ["a: b"], "{r}");
            assert_eq!(header(r, "host"), ["evil"], "{r}");
            assert_eq!(header(r, "x-api-key"), ["K"], "{r}");
            assert_eq!(header(r, "authorization").len(), 1, "{r}");
            assert!(header(r, "content-length").iter().all(|v| v != "3"), "{r}");
        }
        for r in requests.iter().filter(|r| r.starts_with("POST ")) {
            // Messages 以 `x-api-key` 送憑證；OpenAI 相容端點以 `Authorization` 送憑證，不被取代。
            let own = r.contains("/chat/completions");
            let expected = if own { format!("Bearer {O}") } else { "Bearer Z".to_string() };
            assert_eq!(header(r, "authorization"), [expected], "{r}");
        }
    }
}

/// AC-303-03：沒有請求，exit 1，訊息不含名稱與值。
#[test]
fn invalid_headers_stop_before_any_request() {
    for (line, part) in [("X-Bad: “secretval", "value"), ("X Bad: secretval", "name")] {
        let sb = sandbox(NEW, &["X-One: 1", line]);
        let o = sb.run(&["-p", "hi"]);
        assert_eq!(o.code, Some(1), "{}", o.stderr);
        assert_eq!(sb.stub.hits(), 0);
        assert!(o.stderr.contains(&format!("invalid {NEW}: the {part} of header 2 of 2")), "{}", o.stderr);
        let all = format!("{}{}", o.stdout, o.stderr).to_lowercase();
        assert!(!all.contains("secretval") && !all.contains("x-bad") && !all.contains("x bad"), "{all}");
    }
}

/// AC-303-07：舊名有效並警告一次；同時設定時用新名。
#[test]
fn legacy_name_is_a_fallback() {
    let sb = sandbox(OLD, &["X-Tag: old"]);
    let o = sb.run(&["-p", "hi"]);
    assert!(sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["old"]) && sb.stub.hits() > 0);
    assert_eq!(count(&o.stderr, LEGACY_WARNING), 1, "{}", o.stderr);

    let sb = sandbox(OLD, &["X-Tag: old"]).with(NEW, "X-Tag: new");
    let o = sb.run(&["-p", "hi"]);
    assert!(sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["new"]) && sb.stub.hits() > 0);
    assert_eq!(count(&o.stderr, LEGACY_WARNING), 0, "{}", o.stderr);
}

/// AC-303-06：值不出現在輸出、除錯記錄與會話檔；沒有冒號的行只記行號。
#[test]
fn values_are_never_printed() {
    let sb = sandbox(NEW, &["X-Tag: SECRETVAL", "SECRETLINE"]);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["SECRETVAL"]) && sb.stub.hits() > 0);
    sb.assert_not_printed("SECRETVAL", &o);
    sb.assert_not_printed("SECRETLINE", &o);
    let log = std::fs::read_to_string(sb.path("debug.log")).unwrap();
    assert!(log.contains("OMMD_CUSTOM_HEADERS: line 2 ignored"), "{log}");
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod client_timeouts;
```
新：
```
pub mod client_timeouts;
pub mod custom_headers;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic/response.rs`（1 處，用 Edit）

1. 舊：
```
        let response = request
            .json(payload)
            .send()
```
新：
```
        let response = crate::custom_headers::apply(request.json(payload))?
            .send()
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs`（1 處，用 Edit）

1. 舊：
```
        let response = timeout(
            Duration::from_secs(10),
            self.client
                .get(&url)
                .header("x-api-key", &api_key)
                .header("anthropic-version", "2023-06-01")
                .send(),
        )
        .await
```
新：
```
        let request = self.client.get(&url).header("x-api-key", &api_key).header("anthropic-version", "2023-06-01");
        let request = crate::custom_headers::apply(request)?;
        let response = timeout(Duration::from_secs(10), request.send())
        .await
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/moda.rs`（1 處，用 Edit）

1. 舊：
```
        let response = client
            .post(format!("{endpoint}/chat/completions"))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .body(self.body.to_string())
            .send()
```
新：
```
        let request = client
            .post(format!("{endpoint}/chat/completions"))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .body(self.body.to_string());
        let response = crate::custom_headers::apply(request)?
            .send()
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/model_limits.rs`（1 處，用 Edit）

1. 舊：
```
    let response = request.send().await.ok()?;
```
新：
```
    let response = crate::custom_headers::apply(request).ok()?.send().await.ok()?;
```

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/startup.rs`（1 處，用 Edit）

1. 舊：
```
    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {key}"))
        .send()
```
新：
```
    let request = client.get(&url).header("Authorization", format!("Bearer {key}"));
    let response = oh_my_moda_model::custom_headers::apply(request)
        .map_err(|e| format!("{file_id}: {e}"))?
        .send()
```

## 步驟 11：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（1 處，用 Edit）

1. 舊：
```
pub(crate) mod auto_mode_notice;
```
新：
```
pub(crate) mod auto_mode_notice;
pub(crate) mod custom_headers;
```

## 步驟 12：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs`（1 處，用 Edit）

1. 舊：
```
retry_setup::apply();
```
新：
```
retry_setup::apply(); setup::custom_headers::apply();
```

## 步驟 13：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/env.rs`（1 處，用 Edit）

1. 舊：
```
    ("OMMD_BASE_URL", &["ANTHROPIC_BASE_URL"]),
```
新：
```
    ("OMMD_BASE_URL", &["ANTHROPIC_BASE_URL"]),
    ("OMMD_CUSTOM_HEADERS", &["ANTHROPIC_CUSTOM_HEADERS"]),
```

## 步驟 14：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/mcp_expand/credential_names.rs`（1 處，用 Edit）

1. 舊：
```
    "OMMD_AUTH_TOKEN",
```
新：
```
    "OMMD_AUTH_TOKEN",
    "OMMD_CUSTOM_HEADERS",
```

## 步驟 15：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'print q{### 模型請求加上自訂標頭（SA-332）}, chr(10), q{}, chr(10), q{適用於 v0.11.0 起（尚未出版）。}, chr(10), q{}, chr(10), q{經過公司代理或閘道時，可用環境變數 `OMMD_CUSTOM_HEADERS` 替送往模型端點的請求加上標頭。每行一個，格式為 `名稱: 值`。未設定時改用 `ANTHROPIC_CUSTOM_HEADERS`，並顯示一次棄用警告。}, chr(10), q{}, chr(10), q{- 適用於模型請求、模型清單與 `--file` 下載；WebFetch、MCP、更新檢查等其他連線不會帶上。}, chr(10), q{- 名稱不分大小寫，重複時以最後一個為準。空行與沒有冒號的行會忽略。}, chr(10), q{- 可以取代 `x-api-key`、`Host`、`anthropic-version` 等標頭。ommd 已用 `Authorization` 送出金鑰時，自訂的 `Authorization` 不生效。`Content-Length`、`Transfer-Encoding`、`Connection` 一律忽略。}, chr(10), q{- 名稱或值含有標頭不允許的字元（例如彎引號、中文）時，不送出請求並報錯，`-p` 的結束碼為 1。訊息只寫第幾個標頭，不顯示內容。}, chr(10), q{- 目前只讀取環境變數，寫在設定檔 `env` 的值不生效。}, chr(10), q{}, chr(10), q{（對應 SA-332）}, chr(10), q{}, chr(10) if index($_, q{### 模型端點重新導向到其他主機時不跟隨})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd diff --stat docs/usage.md`，應為 14 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 16：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd status --short`（應為 11 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd commit -m 'SA-332: 模型請求加上自訂標頭 OMMD_CUSTOM_HEADERS（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-332-2-swe-ommd show --stat HEAD`（應為 15 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-332-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

COMMIT 36f9f805879262a033ed6bd99bad812b7578eb2d

第 4 項原始輸出：
git status --short：
（無輸出）
git show --stat HEAD：
commit 36f9f805879262a033ed6bd99bad812b7578eb2d (HEAD -> SA-332-2-swe-ommd)
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 11:22:48 2026 +0800

    SA-332: 模型請求加上自訂標頭 OMMD_CUSTOM_HEADERS（試跑）

 docs/usage.md                                      |  14 +++
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs       |   2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/setup.rs      |   1 +
 .../oh-my-moda-cli/src/setup/custom_headers.rs     |  17 +++
 oh-my-moda/crates/oh-my-moda-cli/src/startup.rs    |   6 +-
 oh-my-moda/crates/oh-my-moda-cli/tests/sa332_custom_headers.rs   | 101 +++++++++++++++++
 oh-my-moda/crates/oh-my-moda-config/src/env.rs     |   1 +
 .../src/mcp_expand/credential_names.rs             |   1 +
 .../crates/oh-my-moda-model/src/anthropic.rs       |  11 +-
 .../oh-my-moda-model/src/anthropic/response.rs     |   3 +-
 .../crates/oh-my-moda-model/src/custom_headers.rs  | 125 +++++++++++++++++++++
 .../oh-my-moda-model/src/custom_headers/tests.rs   |  51 +++++++++
 oh-my-moda/crates/oh-my-moda-model/src/lib.rs      |   1 +
 oh-my-moda/crates/oh-my-moda-model/src/moda.rs     |   5 +-
 .../crates/oh-my-moda-model/src/model_limits.rs    |   2 +-
 15 files changed, 324 insertions(+), 17 deletions(-)

測試：未跑測試
