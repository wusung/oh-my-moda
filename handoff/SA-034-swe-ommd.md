# SA-034（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-034（Medium）的一部分：單次 `-p` 的 `--max-budget-usd`（REQ-034 FR-034-01～04、08、09）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd`（分支 `SA-034-swe-ommd`，已建好）。

## 需求
- `-p` 每次模型回應後累計預估花費（含子代理），達到上限就停止，不執行該回應要求的工具，結束碼 1。
- text 只印 `Error: Exceeded USD budget (<金額>)`；json／stream-json 的 `subtype` 為 `error_max_budget_usd`。
- 金額不是大於 0 的數字時結束碼 1，不送出請求；互動模式忽略這個旗標。
- 查不到單價的模型以預設價計算，結果標示 `costBasis: "unknown"`。
- 不做：stream-json 輸入多輪（依賴 REQ-031）、停止背景子代理、快取 token 計價。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 11 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/budget.rs`
```
//! SA-034（REQ-034）：`-p` 的花費累計與 `--max-budget-usd` 上限，主代理與子代理共用同一總額。

use oh_my_moda_model::traits::Usage;
use std::sync::{Mutex, OnceLock};

/// 計算一次回應的花費：回傳（美元，是否以預設價計算）。
pub type Pricer = Box<dyn Fn(&str, &Usage) -> (f64, bool) + Send + Sync>;

struct Budget {
    limit: Option<f64>,
    pricer: Pricer,
}

/// 本次執行的累計花費。
#[derive(Clone, Copy, Debug)]
pub struct Spent {
    pub usd: f64,
    /// 有回應因查無單價而以預設價計算。
    pub default_price: bool,
}

static BUDGET: OnceLock<Budget> = OnceLock::new();
static SPENT: Mutex<Spent> = Mutex::new(Spent { usd: 0.0, default_price: false });

/// 累計花費已達上限。
#[derive(Debug)]
pub struct Exceeded;

impl std::fmt::Display for Exceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Budget limit reached")
    }
}

impl std::error::Error for Exceeded {}

/// `-p` 開始時呼叫一次；`limit` 為 `None` 時只累計、不限制。
pub fn configure(limit: Option<f64>, pricer: Pricer) {
    let _ = BUDGET.set(Budget { limit, pricer });
}

pub fn spent() -> Spent {
    *SPENT.lock().unwrap()
}

/// 計入一次模型回應；累計達到上限時回傳錯誤，呼叫端不得再執行該回應的工具。
pub(crate) fn charge(model: &str, usage: Option<&Usage>) -> Result<(), Exceeded> {
    let Some(budget) = BUDGET.get() else { return Ok(()) };
    let mut total = SPENT.lock().unwrap();
    if let Some(usage) = usage {
        let (usd, default_price) = (budget.pricer)(model, usage);
        total.usd += usd;
        total.default_price |= default_price;
    }
    match budget.limit {
        Some(limit) if total.usd >= limit => Err(Exceeded),
        _ => Ok(()),
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args/max_budget.rs`
```
//! SA-034（REQ-034 FR-034-01）：`--max-budget-usd` 的值。

/// 接受大於 0 的十進位數並保留原字串；其他值以結束碼 1 結束。
pub(crate) fn parse(value: &str) -> Result<String, String> {
    if value.parse::<f64>().is_ok_and(|v| v.is_finite() && v > 0.0) {
        return Ok(value.to_string());
    }
    eprintln!("error: option '--max-budget-usd <amount>' argument '{value}' is invalid. --max-budget-usd must be a number greater than 0");
    std::process::exit(1);
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_budget.rs`
```
//! SA-034（REQ-034）：`-p` 的花費累計與達到 `--max-budget-usd` 時的輸出。

use oh_my_moda_agent::budget;
use oh_my_moda_cli::pricing::{model_cost_or_default, ModelUsage};
use serde_json::{json, Value};
use std::io::Write;

/// 開始累計花費；`amount` 已由參數解析驗證。
pub(super) fn start(amount: Option<&str>) {
    let (pricing, _warnings) = oh_my_moda_config::model_pricing::load_managed();
    let limit = amount.and_then(|a| a.parse().ok());
    budget::configure(limit, Box::new(move |model, usage| {
        let usage = ModelUsage { input_tokens: usage.input_tokens, output_tokens: usage.output_tokens, ..Default::default() };
        model_cost_or_default(model, &usage, &pricing)
    }));
}

/// 在結果物件填入累計花費；用到預設價時標示 `costBasis`。
pub(super) fn with_cost(mut result: Value) -> Value {
    let spent = budget::spent();
    result["total_cost_usd"] = json!(spent.usd);
    if spent.default_price {
        result["costBasis"] = json!("unknown");
    }
    result
}

/// 錯誤為達到花費上限時，輸出結果並以結束碼 1 結束；其他錯誤直接返回。
pub(super) fn finish(error: &anyhow::Error, amount: Option<&str>, output_format: &str, make_result: &dyn Fn(bool, &str, &str) -> Value) {
    if !error.is::<budget::Exceeded>() {
        return;
    }
    let amount = amount.unwrap_or_default();
    if output_format == "text" {
        println!("Error: Exceeded USD budget ({amount})");
    } else {
        let mut result = make_result(true, "error_max_budget_usd", "");
        result.as_object_mut().map(|r| r.remove("result"));
        result["terminal_reason"] = json!("budget_exhausted");
        result["errors"] = json!([format!("Reached maximum budget (${amount})")]);
        println!("{result}");
    }
    let _ = std::io::stdout().flush();
    std::process::exit(1);
}
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa034_max_budget.rs`
```
//! SA-034（REQ-034 AC-034-01～06、08、09）：`--max-budget-usd`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::Sandbox;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// 讀完一個請求；內容是對話請求時回傳 true。
fn read_chat(stream: &TcpStream) -> bool {
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
            break;
        }
        if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = n.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).is_ok() && serde_json::from_slice::<Value>(&body).is_ok_and(|b| b["messages"].is_array())
}

/// 前 `tools` 次對話回覆 Bash 呼叫（建立 `probe<n>.txt`），之後回覆 `MODEL-TEXT`；每次用 1 個 input token。
fn start_model(tools: usize) -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let n = if read_chat(&stream) { seen.fetch_add(1, Ordering::SeqCst) } else { usize::MAX };
            let (block, stop) = if n < tools {
                let input = json!({"command": format!("touch probe{n}.txt")});
                (json!({"type": "tool_use", "id": format!("t{n}"), "name": "Bash", "input": input}), "tool_use")
            } else {
                (json!({"type": "text", "text": "MODEL-TEXT"}), "end_turn")
            };
            let body = json!({"id": "m", "type": "message", "role": "assistant", "model": "stub", "content": [block],
                "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 0}}).to_string();
            let eol = String::from_utf8(vec![13, 10]).unwrap();
            let length = format!("content-length: {}", body.len());
            let head = ["HTTP/1.1 200 OK", "content-type: application/json", &length, "connection: close", "", ""].join(&eol);
            let _ = stream.write_all((head + &body).as_bytes());
        }
    });
    (port, count)
}

/// 每次回應花費 1.1 美元（單價 1 美元／token，乘上 1.1 的地區費率）。
fn priced() -> Sandbox {
    let s = Sandbox::without_servers();
    s.put("managed.json", json!({"modelPricing": {"*": {"input": 1000000, "output": 0}}}));
    s
}

/// 回傳結束碼、stdout、stderr 與對話請求數。
fn run(s: &Sandbox, tools: usize, args: &[&str]) -> (Option<i32>, String, String, usize) {
    let (port, count) = start_model(tools);
    let out = s.command(port).args(args).output().expect("spawn ommd");
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.code(), text(&out.stdout), text(&out.stderr), count.load(Ordering::SeqCst))
}

fn result(stdout: &str) -> Value {
    serde_json::from_str(stdout.lines().last().expect("沒有輸出")).expect("最後一行應為 JSON")
}

fn assert_cost(result: &Value, usd: f64) {
    assert!((result["total_cost_usd"].as_f64().unwrap() - usd).abs() < 1e-9, "{result}");
}

#[test]
fn under_the_limit_or_without_one_succeeds() {
    for limit in [&["--max-budget-usd", "1000"][..], &[]] {
        let args = [&["-p", "go", "--output-format", "json"], limit].concat();
        let (code, stdout, stderr, _) = run(&priced(), 0, &args);
        assert_eq!(code, Some(0), "{stderr}");
        let result = result(&stdout);
        assert_eq!(result["subtype"], "success");
        assert_cost(&result, 1.1);
        assert!(result.get("costBasis").is_none(), "{result}");
    }
}

#[test]
fn text_output_shows_only_the_budget_error() {
    let (code, stdout, stderr, _) = run(&priced(), 0, &["-p", "go", "--max-budget-usd", "0.01"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert_eq!(stdout.trim_end(), "Error: Exceeded USD budget (0.01)");
}

#[test]
fn json_result_reports_the_budget_error() {
    let (code, stdout, stderr, _) = run(&priced(), 0, &["-p", "go", "--max-budget-usd", "0.01", "--output-format", "json"]);
    assert_eq!(code, Some(1), "{stderr}");
    let result = result(&stdout);
    assert_eq!(result["subtype"], "error_max_budget_usd");
    assert_eq!(result["is_error"], true);
    assert_eq!(result["errors"], json!(["Reached maximum budget ($0.01)"]));
    assert!(result.get("result").is_none(), "{result}");
    assert_cost(&result, 1.1);
}

/// 達到上限的回應所要求的工具不執行；未達上限時照常執行。
#[test]
fn tools_of_the_final_response_do_not_run() {
    for (limit, turns) in [("0.01", 1), ("1.5", 2)] {
        let s = priced();
        let args = ["-p", "go", "--permission-mode", "bypassPermissions", "--output-format", "stream-json", "--max-budget-usd", limit];
        let (code, stdout, stderr, requests) = run(&s, 9, &args);
        assert_eq!(code, Some(1), "{stderr}");
        assert_eq!(requests, turns, "{stdout}");
        assert_eq!(stdout.matches("tool_result").count(), turns - 1, "{stdout}");
        for n in 0..turns {
            assert_eq!(s.root.join(format!("proj/probe{n}.txt")).exists(), n + 1 < turns, "probe{n}");
        }
        let result = result(&stdout);
        assert_eq!(result["num_turns"], turns);
        assert_cost(&result, 1.1 * turns as f64);
    }
}

#[test]
fn invalid_amount_stops_before_any_request() {
    for value in ["0", "-1", "abc", "inf"] {
        let (code, _, stderr, requests) = run(&priced(), 0, &["-p", "go", "--max-budget-usd", value]);
        assert_eq!(code, Some(1), "{value}: {stderr}");
        assert!(stderr.contains("must be a number greater than 0"), "{value}: {stderr}");
        assert_eq!(requests, 0, "{value}");
    }
}

/// 沒有單價的模型以預設價計算並標示。
#[test]
fn unknown_model_uses_the_default_price() {
    let args = ["-p", "go", "--output-format", "json", "--max-budget-usd", "0.000001"];
    let (code, stdout, stderr, _) = run(&Sandbox::without_servers(), 0, &args);
    assert_eq!(code, Some(1), "{stderr}");
    assert_eq!(result(&stdout)["costBasis"], "unknown");
}

#[test]
fn interactive_mode_ignores_the_limit() {
    let (port, _) = start_model(0);
    let s = priced();
    let mut cmd = s.command(port);
    let out = cmd.env("OMMD_TRUST_WORKSPACE", "1").args(["--max-budget-usd", "0.01", "hello"]).output().unwrap();
    let text = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert!(text.contains("MODEL-TEXT") && !text.contains("budget"), "{text}");
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub mod autocompact;
```
新：
```
pub mod autocompact;
pub mod budget;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（1 處，用 Edit）

1. 舊：
```
            self.emit_assistant_event(&generation);
```
新：
```
            self.emit_assistant_event(&generation);
            let served = turn_fallback.last_served.clone().unwrap_or_else(|| self.primary_model_name());
            crate::budget::charge(&served, generation.usage.as_ref())?; // SA-034
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/pricing.rs`（1 處，用 Edit）

1. 舊：
```
/// 依 managed settings `modelPricing` 解析單一模型的花費：
```
新：
```
/// 查無單價時採用的模型牌價（SA-034）。
const DEFAULT_PRICE_MODEL: &str = "claude-sonnet-4.5";

/// 同 [`model_cost`]，查無單價時以預設價計算；回傳（花費，是否用了預設價）。
pub fn model_cost_or_default(model: &str, usage: &ModelUsage, pricing: &ModelPricing) -> (f64, bool) {
    if let Some((cost, _)) = model_cost(model, usage, pricing) {
        return (cost, false);
    }
    let factor = match pricing.rule_for(model) {
        Some(PriceRule::Multiplier(f)) => f,
        _ => 1.0,
    };
    let price = model_price(DEFAULT_PRICE_MODEL).unwrap_or_default();
    (estimated_cost_usd(usage, price, factor), true)
}

/// 依 managed settings `modelPricing` 解析單一模型的花費：
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（2 處，用 Edit）

1. 舊：
```
mod marketplace;
```
新：
```
mod marketplace;
mod max_budget;
```

2. 舊：
```
    /// Maximum tokens the model may generate (REQ-015).
```
新：
```
    /// Maximum dollar amount to spend on API calls (only works with --print).
    /// The cost is a client-side estimate and may differ from the actual bill.
    #[arg(long, value_name = "AMOUNT", allow_negative_numbers = true, value_parser = max_budget::parse)]
    pub(crate) max_budget_usd: Option<String>,
    /// Maximum tokens the model may generate (REQ-015).
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（7 處，用 Edit）

1. 舊：
```
use oh_my_moda_cli::pricing::{model_cost, ModelUsage};
use oh_my_moda_config::model_pricing::ModelPricing;
```
新：整行刪除，不留空行。

2. 舊：
```
mod print_code_review;
```
新：
```
mod print_budget;
mod print_code_review;
```

3. 舊：
```
        let started = std::time::Instant::now();
```
新：
```
        let started = std::time::Instant::now();
        print_budget::start(args.max_budget_usd.as_deref());
```

4. 舊：
```
            let total_cost_usd = {
                let (pricing, _warnings) = oh_my_moda_config::model_pricing::load_managed();
                let usage = ModelUsage { input_tokens, output_tokens, ..Default::default() };
                model_cost(&model_name, &usage, &pricing).map(|(c, _)| c).unwrap_or(0.0)
            };
            serde_json::json!({
                "type": "result",
```
新：
```
            print_budget::with_cost(serde_json::json!({
                "type": "result",
```

5. 舊：
```
                "total_cost_usd": total_cost_usd,
```
新：整行刪除，不留空行。

6. 舊：
```
                    "cache_read_input_tokens": 0,
                },
            })
```
新：
```
                    "cache_read_input_tokens": 0,
                },
            }))
```

7. 舊：
```
            Err(e) => {
                let msg = crate::commands::setup_token::describe
```
新：
```
            Err(e) => {
                print_budget::finish(&e, args.max_budget_usd.as_deref(), output_format, &make_result);
                let msg = crate::commands::setup_token::describe
```

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs`（1 處，用 Edit）

1. 舊：
```
    assert_eq!(v["total_cost_usd"], 0.0);
```
新：
```
    assert!(v["total_cost_usd"].as_f64().is_some_and(|c| c > 0.0)); // SA-034：查無單價時以預設價計算
    assert_eq!(v["costBasis"], "unknown");
```

## 步驟 11：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### --no-chrome 選項}{### --max-budget-usd 旗標（SA-034）$n${n}`ommd -p <提示> --max-budget-usd <金額>` 限制這次執行的預估花費（美元），v0.11.0 起可用（尚未出版）：$n$n- 每次模型回應後檢查。累計花費達到上限就停止，不執行該回應要求的工具，結束碼 1。已收到的回應會計入，因此實際花費可能超過上限。$n- 子代理的花費計入同一總額。$n- 金額必須大於 0，否則結束碼 1，不送出請求。$n- 互動模式會忽略這個旗標。$n- 花費是本機預估值，可能與實際帳單不同，也不含快取 token。查不到單價的模型以預設價計算，json 結果會標示 `costBasis: "unknown"`。$n$n（對應 SA-034 / REQ-034）$n$n### --no-chrome 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd diff --stat docs/usage.md`，應為 12 行新增。

## 步驟 12：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd status --short`（應為 7 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd commit -m 'SA-034: 新增 --max-budget-usd（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-034-swe-ommd show --stat HEAD`（應為 11 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-034-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
873c8882345d101592cf164011a9e74227828b56

第 4 項原始輸出：
[SA-034-swe-ommd 873c88823] SA-034: 新增 --max-budget-usd（試跑）
 11 files changed, 317 insertions(+), 11 deletions(-)
 create mode 100644 oh-my-moda/crates/oh-my-moda-agent/src/budget.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/args/max_budget.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_budget.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/tests/sa034_max_budget.rs
 commit 873c8882345d101592cf164011a9e74227828b56
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 04:11:32 2026 +0800

    SA-034: 新增 --max-budget-usd（試跑）

 docs/usage.md                                      |  12 ++
 oh-my-moda/crates/oh-my-moda-agent/src/budget.rs   |  59 ++++++
 oh-my-moda/crates/oh-my-moda-agent/src/lib.rs      |   1 +
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs    |   2 +
 oh-my-moda/crates/oh-my-moda-cli/src/args.rs       |   5 +
 .../crates/oh-my-moda-cli/src/args/max_budget.rs   |  10 ++
 .../src/commands/default.rs  |  16 +--
 .../src/commands/default/print_budget.rs           |  45 ++++++
 oh-my-moda/crates/oh-my-moda-cli/src/pricing.rs    |  16 +++
 .../oh-my-moda-cli/tests/sa012_output_format.rs    |   3 +-
 .../oh-my-moda-cli/tests/sa034_max_budget.rs       | 159 +++++++++++++++++++++
 11 files changed, 317 insertions(+), 11 deletions(-)

status --short：無輸出（已乾淨）
show --stat HEAD：11 個檔

未跑測試
