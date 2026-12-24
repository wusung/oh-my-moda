# SA-335（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-335（P2）：恢復會話時在互動畫面重播先前的對話（REQ-010 FR-010-15～23）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd`（分支 `SA-335-swe-ommd`，已建好）。

## 需求
- 以 `--resume`、`--continue`、`--session-id` 或 `/resume` 載入既有會話後，在接受輸入前印出先前的使用者訊息、助手文字、工具標頭與結果，輸出函式與進行中的畫面共用。
- 只印最後 200 筆紀錄；開頭找不到呼叫的工具結果略過；系統注入的文字不印。
- 工具結果依紀錄的錯誤標記顯示；沒有結果的呼叫顯示 `Interrupted`。
- `/resume` 先清除目前畫面再重播。不送請求、不執行工具、不改寫紀錄；`-p` 與非終端不印。
- 不做：壓縮點說明（目前紀錄沒有壓縮點）、`write` 與 `edit` 的差異顯示（紀錄沒有執行前的內容）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 11 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool_render/replay.rs`
```
//! SA-335（REQ-010 FR-010-15～19）：恢復會話時，把先前的對話印在對話區。
//!
//! 只讀取歷史，不執行工具、不送請求；輸出函式與進行中的畫面共用。

use super::{header, interactive_tty, marker, render_assistant_text, render_tool_result};
use crate::history::HistoryEntry;
use serde_json::Value;

/// 最多重播的紀錄筆數：使用者訊息、助手回覆、工具結果各算一筆（FR-010-17）。
const MAX_ENTRIES: usize = 200;
/// 沒有結果的工具呼叫顯示的文字（FR-010-18）。
const NO_RESULT: &str = "Interrupted";

#[derive(Debug, PartialEq)]
enum Step<'a> {
    User(&'a str),
    Text(&'a str),
    Call { name: &'a str, args: &'a Value, result: Option<(&'a str, bool)> },
}

/// 印出最後 200 筆對話；不是終端時不動作。`echo_user` 印出一則使用者訊息。
pub fn replay_history(entries: &[HistoryEntry], echo_user: impl Fn(&str)) {
    if !interactive_tty() {
        return;
    }
    let steps = steps(entries);
    if steps.is_empty() {
        return;
    }
    for step in steps {
        match step {
            Step::User(text) => echo_user(text),
            Step::Text(text) => render_assistant_text(text),
            Step::Call { name, args, result } => {
                let (text, failed) = result.unwrap_or((NO_RESULT, true));
                header::render_finished_call(name, args, failed);
                render_tool_result(text, failed, None);
            }
        }
    }
    marker::other_block();
}

/// 依時間序列出要印的內容；系統注入的文字與找不到呼叫的工具結果略過。
fn steps(entries: &[HistoryEntry]) -> Vec<Step<'_>> {
    let mut steps = Vec::new();
    for (i, entry) in entries.iter().enumerate().skip(first_shown(entries)) {
        match entry {
            HistoryEntry::User { text } => steps.push(Step::User(text)),
            HistoryEntry::Assistant { text, tool_calls, .. } => {
                if !text.trim().is_empty() {
                    steps.push(Step::Text(text));
                }
                let calls = tool_calls.iter().map(|call| Step::Call {
                    name: &call.name,
                    args: &call.arguments,
                    result: result_of(&call.id, &entries[i + 1..]),
                });
                steps.extend(calls);
            }
            HistoryEntry::ToolResult { .. } | HistoryEntry::Injected { .. } => {}
        }
    }
    steps
}

fn first_shown(entries: &[HistoryEntry]) -> usize {
    let mut shown = entries.iter().enumerate().rev().filter(|(_, e)| !matches!(e, HistoryEntry::Injected { .. }));
    shown.nth(MAX_ENTRIES - 1).map_or(0, |(i, _)| i)
}

/// 呼叫 `id` 的結果；只看下一則使用者訊息或助手回覆之前的紀錄。
fn result_of<'a>(id: &str, later: &'a [HistoryEntry]) -> Option<(&'a str, bool)> {
    for entry in later {
        match entry {
            HistoryEntry::ToolResult { tool_call_id, content, is_error } if tool_call_id == id => {
                return Some((content, *is_error));
            }
            HistoryEntry::User { .. } | HistoryEntry::Assistant { .. } => return None,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool_render/replay/tests.rs`
```
use super::*;
use serde_json::json;

fn entry(value: Value) -> HistoryEntry {
    serde_json::from_value(value).unwrap()
}

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.to_string() }
}

fn result(id: &str, content: &str, is_error: bool) -> HistoryEntry {
    HistoryEntry::ToolResult { tool_call_id: id.to_string(), content: content.to_string(), is_error }
}

/// 助手回覆，附上這些編號的 `bash` 呼叫。
fn assistant(text: &str, ids: &[&str]) -> HistoryEntry {
    let calls: Vec<Value> = ids.iter().map(|id| json!({"id": id, "name": "bash", "arguments": {"command": id}})).collect();
    entry(json!({"type": "assistant", "text": text, "tool_calls": calls}))
}

fn call<'a>(args: &'a Value, result: Option<(&'a str, bool)>) -> Step<'a> {
    Step::Call { name: "bash", args, result }
}

#[test]
fn each_call_is_followed_by_its_own_result() {
    let entries = [
        user("q"),
        assistant("t", &["a", "b", "c"]),
        result("b", "B", true),
        HistoryEntry::Injected { text: "x".to_string() },
        result("a", "A", false),
        assistant("done", &[]),
    ];
    let [a, b, c] = ["a", "b", "c"].map(|id| json!({"command": id}));
    let expected = [
        Step::User("q"),
        Step::Text("t"),
        call(&a, Some(("A", false))),
        call(&b, Some(("B", true))),
        call(&c, None),
        Step::Text("done"),
    ];
    assert_eq!(steps(&entries), expected);
}

#[test]
fn a_reused_id_does_not_take_a_later_result() {
    let entries = [assistant("", &["a"]), user("q"), assistant("", &["a"]), result("a", "A", false)];
    let args = json!({"command": "a"});
    assert_eq!(steps(&entries), [call(&args, None), Step::User("q"), call(&args, Some(("A", false)))]);
}

#[test]
fn only_the_last_200_records_are_shown() {
    let mut entries = vec![assistant("old", &["a"]), result("a", "A", false)];
    entries.extend((0..198).map(|i| user(&i.to_string())));
    assert_eq!(steps(&entries).len(), 200, "剛好 200 筆：文字、呼叫與 198 則訊息");
    entries.push(HistoryEntry::Injected { text: "x".to_string() });
    assert_eq!(steps(&entries).len(), 200, "注入的紀錄不計");
    entries.push(user("new"));
    let shown = steps(&entries);
    assert_eq!(shown.len(), 199, "呼叫已在範圍外，開頭的工具結果略過");
    assert_eq!(shown[0], Step::User("0"));
}

#[test]
fn an_empty_history_shows_nothing() {
    assert!(steps(&[]).is_empty());
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/replay.rs`
```
//! SA-335（REQ-010 FR-010-15）：啟動時或 `/resume` 載入既有會話後，重播先前的對話。

use crate::bottom_bar;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::history::read_history;
use uuid::Uuid;

/// 印出會話 `id` 先前的對話；新會話與讀不到的紀錄不印任何內容。
pub(super) fn print(id: Option<Uuid>) {
    let Some(id) = id else { return };
    let path = SessionStore::with_default_dir().messages_path(&id);
    let entries = read_history(&path).unwrap_or_default();
    oh_my_moda_agent::replay_history(&entries, |text| bottom_bar::echo_queued(&[text]));
}
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa335_replay.rs`
```
//! SA-335：恢復會話時在互動畫面重播先前的對話（REQ-010 AC-010-13、17、19 的一部分）。
#![cfg(target_os = "linux")]

#[path = "d124_support/mod.rs"]
mod d124_support;

use d124_support::*;

/// 建立一個會話：一輪純文字、一輪工具呼叫。回傳會話 ID。
fn recorded(env: &Env) -> String {
    let mut pty = env.start(&[]);
    pty.turn("hello-one");
    pty.turn("run-env two");
    pty.exit();
    env.other_session(&[])
}

/// `needles` 依序出現在 `text`。
#[track_caller]
fn assert_order(text: &str, needles: &[&str]) {
    let mut rest = text;
    for needle in needles {
        rest = rest.split_once(needle).unwrap_or_else(|| panic!("沒有依序出現 {needle}：{text}")).1;
    }
}

const SHOWN: [&str; 5] = ["❯ hello-one", "REPLY-1.", "❯ run-env two", "Bash(echo", "REPLY-3."];

#[test]
fn resuming_at_startup_shows_the_earlier_conversation() {
    let env = Env::new();
    let id = recorded(&env);
    let requests = env.request_count();
    let log = std::fs::read(env.path("sessions").join(format!("{id}.messages.jsonl"))).unwrap();
    for args in [vec!["--resume", id.as_str()], vec!["--continue"], vec!["--session-id", id.as_str()]] {
        let pty = env.start(&args);
        pty.wait_for("REPLY-3.");
        let text = pty.text();
        let (_, after) = text.split_once("(loaded)").expect("Session 列");
        assert_order(after, &SHOWN);
        pty.exit();
    }
    assert_eq!(env.request_count(), requests, "重播不送請求");
    assert_eq!(env.tool_ids().len(), 1, "重播不執行工具");
    assert_eq!(std::fs::read(env.path("sessions").join(format!("{id}.messages.jsonl"))).unwrap(), log);
}

#[test]
fn a_new_session_replays_nothing() {
    let env = Env::new();
    recorded(&env);
    let pty = env.start(&[]);
    assert!(!pty.text().contains("REPLY-"), "{}", pty.text());
    pty.exit();
}

#[test]
fn slash_resume_replaces_the_conversation_on_screen() {
    let env = Env::new();
    recorded(&env);
    let mut pty = env.start(&[]);
    pty.turn("other-topic");
    pty.resume("hello-one");
    pty.wait_until("重播", || pty.text().matches("REPLY-3.").count() == 1);
    let clear = format!("{}[2J", char::from(27));
    let text = pty.text();
    let (_, after) = text.rsplit_once(&clear).expect("清除畫面");
    assert_order(after, &SHOWN);
    assert!(!after.contains("other-topic"), "{after}");
    pty.exit();
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs`（2 處，用 Edit）

1. 舊：
```
mod marker;
mod result;
```
新：
```
mod marker;
mod replay;
mod result;
```

2. 舊：
```
pub(crate) use marker::turn;
```
新：
```
pub(crate) use marker::turn;
pub use replay::replay_history;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/lib.rs`（1 處，用 Edit）

1. 舊：
```
pub use tool_render::{bullet_glyph, set_
```
新：
```
pub use tool_render::{bullet_glyph, replay_history, set_
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool_render/marker.rs`（2 處，用 Edit）

1. 舊：
```
/// 印出一列標頭；`text` 接在標記之後。
pub(super) fn print_header(text: &str, repaintable: bool) {
    let mut state = state();
    let gap = if state.after_tool { "
```
新：
```
/// 印出一列執行中的標頭；`text` 接在標記之後。
pub(super) fn print_header(text: &str, repaintable: bool) {
    print_marked(text, Color::Muted, repaintable);
}

/// 印出一列已結束的標頭，標記直接是結果的顏色（重播，SA-335）。
pub(super) fn print_finished_header(text: &str, failed: bool) {
    print_marked(text, if failed { Color::Error } else { Color::Success }, false);
}

fn print_marked(text: &str, color: Color, repaintable: bool) {
    let mut state = state();
    let gap = if state.after_tool { "
```

2. 舊：
```
painted(Color::Muted, ColorDepth::for_stdout())
```
新：
```
painted(color, ColorDepth::for_stdout())
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool_render/header.rs`（1 處，用 Edit）

1. 舊：
```
    let (name, summary) = header_text(tool_name, args, terminal_width());
    let bold = Style { bold: true, ..Style::default() };
    let text = format!("{}{summary}", bold.paint(&name, ColorDepth::for_stdout()));
    marker::print_header(&text, !prints_by_itself(tool_name, args));
}
```
新：
```
    marker::print_header(&styled_header(tool_name, args), !prints_by_itself(tool_name, args));
}

/// 印出已結束的呼叫的標頭（重播，SA-335）；呼叫端已確認是終端。
pub(super) fn render_finished_call(tool_name: &str, args: &Value, failed: bool) {
    marker::print_finished_header(&styled_header(tool_name, args), failed);
}

fn styled_header(tool_name: &str, args: &Value) -> String {
    let (name, summary) = header_text(tool_name, args, terminal_width());
    let bold = Style { bold: true, ..Style::default() };
    format!("{}{summary}", bold.paint(&name, ColorDepth::for_stdout()))
}
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（2 處，用 Edit）

1. 舊：
```
mod queued;
```
新：
```
mod queued;
mod replay;
```

2. 舊：
```
    let _bar = bottom_bar::session(); //
```
新：
```
    let _bar = bottom_bar::session(); replay::print(active_session); //
```

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/session_switch.rs`（2 處，用 Edit）

1. 舊：
```
                if self.current.id != Some(id) {
```
新：
```
                println!("{CLEAR_SCREEN}"); // 先清畫面，切換時的警告才看得到
                if self.current.id != Some(id) {
```

2. 舊：
```
                println!("Session: {id} (loaded)");
```
新：
```
                println!("Session: {id} (loaded)");
                super::replay::print(Some(id));
```

## 步驟 11：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ .= q{- 以 `--resume`、`--continue`、`--session-id` 或 `/resume` 恢復會話時，互動畫面會先印出先前的對話（尚未出版），最多最後 200 筆紀錄；`/resume` 會先清除目前畫面。這只影響畫面，不送出請求、不重新執行工具；`-p` 不印。}.chr(10) if index($_, q{- `/resume` 與 `/teleport` 使用同一條切換路徑})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd diff --stat docs/usage.md`，應為 1 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 12：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd status --short`（應為 7 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd commit -m 'SA-335: 恢復會話時重播先前的對話（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd show --stat HEAD`（應為 11 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-335-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

3030845c0b270eb9ccd358d297eda7f518fc4ebe

第 4 項原始輸出：
```
commit 3030845c0b270eb9ccd358d297eda7f518fc4ebe
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 13:06:31 2026 +0800

    SA-335: 恢復會話時重播先前的對話（試跑）

 docs/usage.md                                      |  1 +
 oh-my-moda/crates/oh-my-moda-agent/src/lib.rs      |  2 +-
 .../crates/oh-my-moda-agent/src/tool_render.rs     |  2 +
 .../oh-my-moda-agent/src/tool_render/header.rs     | 12 ++-
 .../oh-my-moda-agent/src/tool_render/marker.rs     | 13 +++-
 .../oh-my-moda-agent/src/tool_render/replay.rs     | 87 ++++++++++++++++++++++
 .../src/tool_render/replay/tests.rs                | 71 ++++++++++++++++++
 .../crates/oh-my-moda-cli/src/interactive.rs       |  3 +-
 .../oh-my-moda-cli/src/interactive/replay.rs       | 14 ++++
 .../src/interactive/session_switch.rs              |  2 +
 .../crates/oh-my-moda-cli/tests/sa335_replay.rs    | 71 ++++++++++++++++++
 11 files changed, 272 insertions(+), 6 deletions(-)
```

狀態：未跑測試（ handoff 規則禁止跑 cargo / 執行 ommd）。


## 退回修正 1
交接單的內容有錯（不是你的錯）：`interactive/replay.rs` 的 `bottom_bar` 來源寫錯，無法編譯。其他檔不用改。依序用 Bash 逐字執行，每項貼原始輸出。

1. 執行：
```
perl -pi -e '$_=q{} if index($_, q{use crate::bottom_bar})==0; $_ .= q{use oh_my_moda_cli::bottom_bar;}.chr(10) if index($_, q{use oh_my_moda_agent::history})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/replay.rs
```
2. 執行 `sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/replay.rs`
輸出必須以 `15abf4114bcd168c4b3c5ef5dafacfab49cc307ba549c111631c3b7a44709203` 開頭；不同就停下來回報，不要自行改檔，不要提交。
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd commit -am 'SA-335: 修正 bottom_bar 的來源（試跑）'`
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
