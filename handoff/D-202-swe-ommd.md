# D-202（第一部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-202（defect，Medium）的一部分：Stop hook 的判定合併（REQ-004 FR-004-11）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd`（分支 `D-202-swe-ommd`，已建好）。

## 需求
- 執行全部 Stop hook 後才合併；任一 hook 回 `continue: false` 就結束回合，優先於 `block` 與 exit 2。
- 合法 JSON 在其他結束碼時照樣採用；只採用整個 stdout 是一個 JSON 物件、欄位型別正確的輸出。
- `block` 前後夾雜文字時不採用，每個 hook 每個會話警告一次。
- 不做：`additionalContext`、`stopReason` 的顯示、次數上限、`stop_hook_active`、`-p` 的輸出內容。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`，不要用 Read tool 讀整份大檔。
- Edit 的舊文字可能只是一行的一部分：只換寫明的文字，不要改動同一行的其他部分或相鄰行。
- 程式碼照下文逐字抄，反斜線只照下文，不要另外加。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/hook/stop.rs`
```
//! Stop hook 輸出的判定與合併（D-202；REQ-004 FR-004-11）。
//!
//! 只採用整個 stdout 是一個 JSON 物件、欄位型別正確的輸出。`additionalContext` 尚未支援。
use super::decision::parse_stdout_json;
use super::failure::display_name;
use super::{HookOutcome, StopDecision, format_hook_failure, non_empty, timeout_detail};
use oh_my_moda_config::settings::HookCommand;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::Mutex;

/// 一個 Stop hook 的結果。
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct StopVerdict {
    /// 要求繼續對話的理由；空的代表沒有要求。
    pub reasons: Vec<String>,
    /// `continue: false`：結束回合，優先於所有理由。
    pub end: bool,
    /// 不阻擋的失敗細節。
    pub failure: Option<String>,
    /// `block` 前後夾雜文字，因此沒有採用（OQ-2）。
    pub mixed_block: bool,
}

/// 把一個 hook 的執行結果換成判定。
pub(super) fn judge(outcome: HookOutcome) -> StopVerdict {
    let (stdout, exit2, failure) = match outcome {
        HookOutcome::Success { stdout } => (stdout, None, None),
        HookOutcome::Exit2 { stdout, stderr } => (stdout, Some(stderr), None),
        HookOutcome::Exited { code: Some(code), stdout, stderr } => (stdout, None, Some(failed(Some(code), stderr))),
        HookOutcome::Exited { code: None, stderr, .. } => return only_failure(failed(None, stderr)),
        HookOutcome::Failed { code, stderr } => return only_failure(failed(code, stderr)),
        HookOutcome::TimedOut(limit) => return only_failure(failed(None, timeout_detail(limit))),
    };
    let blocked_by_exit = exit2.is_some();
    let mut reasons: Vec<String> = exit2.and_then(non_empty).into_iter().collect();
    let (block, end, problem) = match parse(&stdout) {
        Ok((block, end)) => (block, end, None),
        Err(problem) => (None, false, Some(format!("(invalid output): {problem}"))),
    };
    reasons.extend(block);
    if blocked_by_exit && reasons.is_empty() {
        reasons.push("blocked by Stop hook (exit 2)".to_string());
    }
    // 合法的判定在其他結束碼時照樣採用，不算失敗。
    let decided = end || !reasons.is_empty();
    let failure = failure.or(problem).filter(|_| !decided);
    StopVerdict { mixed_block: !decided && is_mixed_block(&stdout), reasons, end, failure }
}

/// 依設定順序合併全部 hook 的判定。
pub(super) fn merge(verdicts: Vec<StopVerdict>) -> StopDecision {
    if verdicts.iter().any(|v| v.end) {
        return StopDecision::Allow;
    }
    let reasons: Vec<String> = verdicts.into_iter().flat_map(|v| v.reasons).collect();
    if reasons.is_empty() { StopDecision::Allow } else { StopDecision::Block(reasons.join("\n")) }
}

/// 要印給使用者的警告；夾雜文字的警告每個 hook 每個會話只有一次。
pub(super) fn warnings(session_id: &str, hook: &HookCommand, verdict: &StopVerdict) -> Vec<String> {
    static WARNED: Mutex<Option<HashSet<(String, String)>>> = Mutex::new(None);
    let mut out = Vec::new();
    if let Some(failure) = &verdict.failure {
        out.push(format!("warning: Stop hook failed {failure}; ignoring"));
    }
    if verdict.mixed_block {
        let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
        if warned.get_or_insert_with(HashSet::new).insert((session_id.to_string(), format!("{hook:?}"))) {
            out.push(format!(
                "warning: Stop hook [{}]: the output is not a single JSON object; its \"block\" decision is ignored",
                display_name(hook)
            ));
        }
    }
    out
}

fn failed(code: Option<i32>, stderr: String) -> String {
    let summary = format_hook_failure(code, &stderr);
    format!("({summary}): {}", non_empty(stderr).unwrap_or_else(|| "no stderr".to_string()))
}

fn only_failure(failure: String) -> StopVerdict {
    StopVerdict { failure: Some(failure), ..Default::default() }
}

/// `(block 的理由, 是否結束回合)`；純文字沒有判定，`Err` 為欄位不合格式的原因。
fn parse(stdout: &str) -> Result<(Option<String>, bool), String> {
    let Ok(Value::Object(output)) = serde_json::from_str::<Value>(stdout.trim()) else {
        return Ok((None, false));
    };
    let end = match output.get("continue") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(go_on)) => !go_on,
        Some(other) => return Err(format!("invalid continue {other}: expected a boolean")),
    };
    let reason = match output.get("reason") {
        None | Some(Value::Null) => None,
        Some(Value::String(reason)) => non_empty(reason.clone()),
        Some(other) => return Err(format!("invalid reason {other}: expected a string")),
    };
    match output.get("decision") {
        None | Some(Value::Null) => Ok((None, end)),
        Some(Value::String(d)) if d == "approve" => Ok((None, end)),
        Some(Value::String(d)) if d == "block" => {
            Ok((Some(reason.unwrap_or_else(|| "blocked by Stop hook".to_string())), end))
        }
        Some(other) => Err(format!("invalid decision {other}: expected one of \"approve\"|\"block\"")),
    }
}

fn is_mixed_block(stdout: &str) -> bool {
    serde_json::from_str::<Value>(stdout.trim()).is_err()
        && parse_stdout_json(stdout).is_some_and(|v| v.get("decision").and_then(Value::as_str) == Some("block"))
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/hook/stop/tests.rs`
```
use super::{judge, warnings};
use crate::{Hooks, StopDecision};
use crate::hook::HookOutcome;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};

const BLOCK: &str = r#"echo '{"decision":"block","reason":"RB"}'"#;
const END: &str = r#"echo '{"continue":false,"stopReason":"SR"}'"#;

fn hook(command: &str) -> HookCommand {
    HookCommand { command: command.to_string(), ..Default::default() }
}

async fn run(commands: &[&str]) -> StopDecision {
    let mut settings = Settings::default();
    let hooks = commands.iter().map(|c| hook(c)).collect();
    settings.hooks.hooks.insert("Stop".to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings).run_stop("sess", "/tmp", None).await
}

fn block(reason: &str) -> StopDecision {
    StopDecision::Block(reason.to_string())
}

/// AC-004-09 a2：其他結束碼的合法 JSON 照樣採用。
#[tokio::test]
async fn block_is_adopted_on_other_exit_codes() {
    assert_eq!(run(&[&format!("{BLOCK}; exit 1")]).await, block("RB"));
    assert_eq!(run(&[&format!("{BLOCK}; echo ERR >&2; exit 2")]).await, block("ERR\nRB"));
    assert_eq!(run(&["exit 2"]).await, block("blocked by Stop hook (exit 2)"));
}

/// AC-004-09 a4：`continue: false` 優先於 `block` 與任何結束碼。
#[tokio::test]
async fn continue_false_ends_the_turn() {
    let both = r#"echo '{"continue":false,"decision":"block","reason":"RB"}'"#;
    for command in [both.to_string(), END.to_string(), format!("{END}; exit 1"), format!("{END}; echo ERR >&2; exit 2")] {
        assert_eq!(run(&[&command]).await, StopDecision::Allow, "{command}");
    }
}

/// AC-004-09 a5：兩種順序結果相同，而且兩個 hook 都有執行。
#[tokio::test]
async fn every_hook_runs_before_merging() {
    let dir = tempfile::tempdir().unwrap();
    for (n, pair) in [[BLOCK, END], [END, BLOCK]].iter().enumerate() {
        let marks: Vec<_> = (0..2).map(|i| dir.path().join(format!("{n}-{i}"))).collect();
        let commands: Vec<_> = pair.iter().zip(&marks).map(|(c, m)| format!("touch '{}'; {c}", m.display())).collect();
        assert_eq!(run(&[&commands[0], &commands[1]]).await, StopDecision::Allow);
        assert!(marks.iter().all(|m| m.exists()));
    }
    assert_eq!(run(&[BLOCK, "echo ERR >&2; exit 2"]).await, block("RB\nERR"));
}

/// AC-004-09 a7：欄位型別錯誤時整份輸出無效。
#[test]
fn malformed_fields_are_ignored_with_a_warning() {
    for stdout in [
        r#"{"decision":"block","reason":1}"#,
        r#"{"decision":"block","continue":"false"}"#,
        r#"{"decision":"Block","reason":"RB"}"#,
    ] {
        let verdict = judge(HookOutcome::Success { stdout: stdout.to_string() });
        assert!(verdict.reasons.is_empty() && !verdict.end, "{stdout}");
        assert!(warnings("malformed", &hook("x"), &verdict)[0].contains("(invalid output)"), "{stdout}");
    }
}

/// OQ-2：前後夾雜文字的 `block` 不採用，每個 hook 每個會話警告一次。
#[test]
fn block_mixed_with_text_warns_once() {
    let stdout = "done {\"decision\":\"block\",\"reason\":\"RB\"}".to_string();
    let verdict = judge(HookOutcome::Success { stdout });
    assert!(verdict.mixed_block && verdict.reasons.is_empty());
    assert_eq!(warnings("mixed", &hook("x"), &verdict).len(), 1);
    assert!(warnings("mixed", &hook("x"), &verdict).is_empty());
    assert_eq!(warnings("mixed", &hook("y"), &verdict).len(), 1);
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs`（7 處，用 Edit）

1. 舊：
```
//! - any other non-zero exit → a warning is printed to stderr and the stop is allowed.
//! - exit 0 without a block decision → allow.
```
新：
```
//! - stdout with `{"continue":false}` → allow, whatever the other hooks answer.
//! - any other non-zero exit without a valid decision → a warning is printed to
//!   stderr and the stop is allowed.
//! - exit 0 without a block decision → allow.
//!
//! All hooks run before their answers are merged, see `hook/stop.rs`.
```

2. 舊：
```
mod spawn;
mod timeout;
```
新：
```
mod spawn;
mod stop;
mod timeout;
```

3. 舊：
```
use decision::parse_stdout_json;
```
新：整行刪除，不留空行。

4. 舊：
```
    Exit2 { stderr: String },
```
新：
```
    Exit2 { stdout: String, stderr: String },
```

5. 舊：
```
        for hook in self.matching_hooks("Stop", "") {
            match self.run_handler("Stop", &hook, &context, self.heartbeat_enabled).await {
                HookOutcome::Success { stdout } => {
                    if let Some(reason) = parse_stop_block(&stdout) {
                        return StopDecision::Block(reason);
                    }
                }
                HookOutcome::Exit2 { stderr } => {
                    let reason = non_empty(stderr)
                        .unwrap_or_else(|| "blocked by Stop hook (exit 2)".to_string());
                    return StopDecision::Block(reason);
                }
                HookOutcome::Failed { code, stderr } | HookOutcome::Exited { code, stderr, .. } => {
                    eprintln!(
                        "warning: Stop hook failed ({}): {}; ignoring",
                        format_hook_failure(code, &stderr),
                        non_empty(stderr).unwrap_or_else(|| "no stderr".to_string())
                    );
                }
                HookOutcome::TimedOut(limit) => {
                    let detail = timeout_detail(limit);
                    eprintln!(
                        "warning: Stop hook failed ({}): {detail}; ignoring",
                        format_hook_failure(None, &detail)
                    );
                }
            }
        }
        StopDecision::Allow
```
新：
```
        let mut verdicts = Vec::new();
        for hook in self.matching_hooks("Stop", "") {
            let outcome = self.run_handler("Stop", &hook, &context, self.heartbeat_enabled).await;
            let verdict = stop::judge(outcome);
            for warning in stop::warnings(session_id, &hook, &verdict) {
                eprintln!("{warning}");
            }
            verdicts.push(verdict);
        }
        stop::merge(verdicts)
```

6. 舊：
```
/// Top-level `{"decision":"block","reason":"..."}` → reason.
fn parse_stop_block(stdout: &str) -> Option<String> {
    let v = parse_stdout_json(stdout)?;
    if v.get("decision").and_then(Value::as_str) != Some("block") {
        return None;
    }
    let reason = v
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "blocked by Stop hook".to_string());
    Some(reason)
}
```
新：整段刪除，連同後面的一個空行。刪除後，前一個函式與 `pub(crate) async fn run_hook_command(` 之間只留一個空行。

7. 舊：
```
HookOutcome::Exit2 { stderr },
```
新：
```
HookOutcome::Exit2 { stdout, stderr },
```

## 步驟 4：另外兩個檔各一處，用 Edit

`/home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/hook/decision.rs`
舊：
```
HookOutcome::Exit2 { stderr } => {
```
新：
```
HookOutcome::Exit2 { stderr, .. } => {
```

`/home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/oh-my-moda/crates/oh-my-moda-hooks/src/interrupt.rs`
舊：
```
HookOutcome::Exit2 { stderr } => {
```
新：
```
HookOutcome::Exit2 { stderr, .. } => {
```

## 步驟 5：usage
用 Bash 依序執行下列兩個指令，不要自行搜尋其他 usage.md：
```
perl -pi -e 's/；`Stop` hook 同時輸出 `\"decision\": \"block\"` 與 `\"continue\": false` 時，對話仍會繼續（D-202）。/；`Stop` hook 的 `stopReason` 不會顯示（D-202）。/' /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/docs/usage.md
perl -pi -e 's/Stop 用 `decision: \"block\"` 與 `reason` 讓模型繼續 \|/Stop 用 `decision: "block"` 與 `reason` 讓模型繼續，任一 hook 輸出 `continue: false` 則結束回合 |/' /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/docs/usage.md
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd diff --stat`（應為 4 個檔）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd status --short`（另有 `stop.rs` 與 `stop/`）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd commit -m 'D-202: Stop hook 全部執行後才合併，continue: false 優先（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-202-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## 退回修正 1（步驟 1～4 已完成且正確，不要重做、不要重讀）
規則：所有指令用 Bash tool 實際執行。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
1. 用 Bash 執行（取代步驟 5 的指令，逐字照抄，指令中沒有引號跳脫）：
```
perl -pi -e 's/；`Stop` hook 同時輸出 .*對話仍會繼續（D-202）。/；`Stop` hook 的 `stopReason` 不會顯示（D-202）。/' /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/docs/usage.md
perl -pi -e 's/與 `reason` 讓模型繼續 [|]/與 `reason` 讓模型繼續，任一 hook 輸出 `continue: false` 則結束回合 |/' /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd/docs/usage.md
```
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-202-swe-ommd diff --stat docs/usage.md`。應為 1 個檔、2 行新增、2 行刪除。
3. 依序完成步驟 6 的第 2～6 項。

## Reply
d87df4d3050e89eaf4f0701c59452e854bd333fd

第 4 項原始輸出：

```
commit d87df4d3050e89eaf4f0701c59452e854bd333fd
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 00:54:34 2026 +0800

    D-202: Stop hook 全部執行後才合併，continue: false 優先（試跑）

 docs/usage.md                                      |   4 +-
 oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs     |  60 +++--------
 .../crates/oh-my-moda-hooks/src/hook/decision.rs   |   2 +-
 .../crates/oh-my-moda-hooks/src/hook/stop.rs       | 119 +++++++++++++++++++++
 .../crates/oh-my-moda-hooks/src/hook/stop/tests.rs |  77 +++++++++++++
 .../crates/oh-my-moda-hooks/src/interrupt.rs       |   2 +-
 6 files changed, 215 insertions(+), 49 deletions(-)
```

未跑測試
