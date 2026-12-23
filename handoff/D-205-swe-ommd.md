# D-205（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-205（High）：對話內容被移除時說明移除的則數；不改移除的行為。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd`（分支 `D-205-swe-ommd`，已建好）。

## 需求
- 恢復會話時超過歷史上限：說明移除幾則、約多少 token，並提示可用 `OMMD_HISTORY_BUDGET` 調高。
- 自動壓縮移除訊息時：說明移除幾則，且沒有保留內容摘要。
- 每次載入會話後各提示一次；沒有移除時不提示；不顯示對話內容。
- 提示寫到 stderr，`-p` 的 stdout 與結束碼不變。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/history/removal_notice.rs`
```
//! D-205：較早的對話被移除時的提示；只說明數量，不顯示對話內容。

use super::HistoryRecorder;
use std::sync::atomic::{AtomicBool, Ordering};

/// 已提示過的原因；每次載入會話後各提示一次。
#[derive(Default)]
pub(super) struct Shown {
    budget: AtomicBool,
    compaction: AtomicBool,
}

impl HistoryRecorder {
    /// 超過歷史上限而沒有送給模型的訊息。
    pub(crate) fn notify_over_budget(&self, messages: usize, tokens: u64) {
        show_once(&self.removal_shown.budget, messages, || {
            format!("較早的 {messages} 則訊息（約 {tokens} token）超過歷史上限，不會送給模型。可用環境變數 OMMD_HISTORY_BUDGET 調高上限。")
        });
    }

    /// 自動壓縮移除的訊息。
    pub(crate) fn notify_compaction(&self, messages: usize) {
        show_once(&self.removal_shown.compaction, messages, || {
            format!("自動壓縮移除了較早的 {messages} 則訊息，沒有保留內容摘要。可用 --autocompact 調整門檻，0 為關閉。")
        });
    }
}

/// 寫到 stderr，不影響 `-p` 的 stdout。
fn show_once(shown: &AtomicBool, messages: usize, text: impl FnOnce() -> String) {
    if messages > 0 && !shown.swap(true, Ordering::SeqCst) {
        eprintln!("ommd: {}", text());
        oh_my_moda_config::terminal_output::note();
    }
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_/compact_history.rs`
```
//! 回合開始時的自動壓縮與提示（D-205）。

use super::AgenticLoop;
use crate::history::TRUNCATION_MARKER_PREFIX;

impl AgenticLoop {
    /// 達到門檻時壓縮歷史，並提示移除了幾則訊息。
    pub(super) fn compact_history(&mut self) {
        let before = self.history.len();
        // 歷史上限的截斷標記不是對話訊息，不計入則數。
        let marker = self.history.first().is_some_and(|g| g.text.starts_with(TRUNCATION_MARKER_PREFIX));
        if !crate::autocompact::apply_autocompact(&self.settings, &mut self.history) || before < 2 {
            return;
        }
        // 移除的訊息換成一則壓縮標記。
        let removed = before + 1 - self.history.len() - usize::from(marker);
        if let Some(recorder) = &self.history_recorder {
            recorder.notify_compaction(removed);
        }
    }
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d205_removal_notice.rs`
```
//! D-205：恢復會話超過歷史上限，或自動壓縮移除訊息時，說明移除的則數。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use std::process::{Command, Output};

const OVER_BUDGET: &str = "超過歷史上限";
const COMPACTED: &str = "自動壓縮移除了";

/// 有兩個回合（四則訊息）的會話；每則使用者訊息約 1,500 token。
fn two_turns() -> Sandbox {
    let s = Sandbox::without_servers();
    let text = "word ".repeat(1200);
    for args in [&["-p", text.as_str()][..], &["-p", "-c", text.as_str()]] {
        let (port, _) = start_stub();
        let out = s.command(port).args(args).output().expect("spawn ommd");
        assert!(out.status.success(), "{}", stderr(&out));
        assert!(!stderr(&out).contains(OVER_BUDGET) && !stderr(&out).contains(COMPACTED), "{}", stderr(&out));
    }
    s
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// 以 `-p -c` 接續；stdout 只有回覆。
fn resume(s: &Sandbox, set: impl FnOnce(&mut Command)) -> String {
    let (port, _) = start_stub();
    let mut cmd = s.command(port);
    cmd.args(["-p", "-c", "next"]);
    set(&mut cmd);
    let out = cmd.output().expect("spawn ommd");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "done");
    stderr(&out)
}

#[test]
fn print_mode_reports_messages_over_the_budget() {
    let text = resume(&two_turns(), |cmd| {
        cmd.env("OMMD_HISTORY_BUDGET", "100");
    });
    assert!(text.contains("較早的 2 則訊息") && text.contains(OVER_BUDGET), "{text}");
    assert!(text.contains("OMMD_HISTORY_BUDGET"), "{text}");
    assert!(!text.contains("word word"), "不得顯示對話內容：{text}");
}

#[test]
fn print_mode_reports_compacted_messages() {
    let text = resume(&two_turns(), |cmd| {
        cmd.args(["--autocompact", "2000"]);
    });
    assert!(text.contains("自動壓縮移除了較早的 3 則訊息"), "{text}");
    assert!(!text.contains(OVER_BUDGET), "{text}");
}

#[test]
fn nothing_is_reported_when_nothing_is_removed() {
    let text = resume(&two_turns(), |_| {});
    assert!(!text.contains(OVER_BUDGET) && !text.contains(COMPACTED), "{text}");
}

/// 互動模式：同一次恢復有兩個回合，也只提示一次。
#[test]
fn interactive_mode_reports_once_per_resume() {
    for (args, notice) in [(&["--autocompact", "0"][..], OVER_BUDGET), (&["--autocompact", "2000"], COMPACTED)] {
        let s = two_turns();
        s.put("proj/input.txt", format!("again{}", 10u8 as char));
        let (port, bodies) = start_stub();
        let mut cmd = s.command(port);
        if notice == OVER_BUDGET {
            cmd.env("OMMD_HISTORY_BUDGET", "100");
        }
        cmd.env("OMMD_TRUST_WORKSPACE", "1").args(args).args(["-c", "first"]);
        cmd.stdin(std::fs::File::open(s.root.join("proj/input.txt")).unwrap());
        let out = cmd.output().expect("spawn ommd");
        let sent = bodies.lock().unwrap().iter().filter(|b| b["messages"].is_array()).count();
        assert!(sent >= 2, "應有兩個回合：{sent}");
        assert_eq!(stderr(&out).matches(notice).count(), 1, "{}", stderr(&out));
    }
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/history.rs`（3 處，用 Edit）

1. 舊：
```
pub mod live_turn;
mod repair;
```
新：
```
pub mod live_turn;
mod removal_notice;
mod repair;
```

2. 舊：
```
    live: Arc<Mutex<live_turn::LiveTurn>>,
    file_ok: bool,
```
新：
```
    live: Arc<Mutex<live_turn::LiveTurn>>,
    removal_shown: Arc<removal_notice::Shown>,
    file_ok: bool,
```

3. 舊：
```
            live: Arc::default(),
```
新：
```
            live: Arc::default(),
            removal_shown: Arc::default(),
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent/history_injection.rs`（1 處，用 Edit）

1. 舊：
```
            if outcome.truncated {
                injected.push(
```
新：
```
            if outcome.truncated {
                recorder.notify_over_budget(outcome.dropped_messages, outcome.dropped_tokens);
                injected.push(
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（1 處，用 Edit）

1. 舊：
```
mod block_gate;
```
新：
```
mod block_gate;
mod compact_history;
```

## 步驟 7：`loop_.rs` 的兩處壓縮呼叫改用新函式
用 Bash 執行（逐字照抄）：
```
perl -pi -e 's{crate::autocompact::apply_autocompact[(]&self.settings, &mut self.history[)];}{self.compact_history();}' /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs
```

## 步驟 8：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{（已知限制，D-205）。[*][*] 下列情況會移除先前的對話，而且沒有提示：}{（已知限制，D-205）。** 下列情況會移除先前的對話。v0.11.0 起會提示移除了幾則訊息，每次恢復會話後各提示一次（尚未出版）；`-p` 的提示寫到 stderr。之前的版本沒有提示。}' /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd diff --stat docs/usage.md`，應為 1 行修改（1 行新增、1 行刪除）。

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd commit -m 'D-205: 對話內容被移除時顯示則數（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd show --stat HEAD`（應為 7 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-205-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 17d8b3fd96e56f5907dc1b676e41bc74b3e6a7b9
第 4 項原始輸出：
`git status --short`：無輸出（已乾淨）。
`git show --stat HEAD`：commit 17d8b3fd96e56f5907dc1b676e41bc74b3e6a7b9，6 個檔（6 files changed, 149 insertions(+), 2 deletions(-)），分別為 history_injection.rs、history.rs、history/removal_notice.rs、loop_.rs、loop_/compact_history.rs、tests/d205_removal_notice.rs。
未跑測試。


## 退回修正 1
檢查 commit 17d8b3fd9 發現步驟 8 沒有生效：`docs/usage.md` 沒有修改，提交只有 6 個檔（應為 7 個）。原因：上次改到了另一個檔。要改的是 worktree 根目錄下的 `docs/usage.md`，不是 `oh-my-moda/docs/usage.md`；路徑請照抄。

依序用 Bash 逐字執行，每項貼原始輸出。

1. 修改 usage。執行：
```
perl -pi -e 's{，而且沒有提示：}{。v0.11.0 起會提示移除了幾則訊息，每次恢復會話後各提示一次（尚未出版）；`-p` 的提示寫到 stderr。之前的版本沒有提示。} if /D-205/' /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd/docs/usage.md
```
2. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd diff --stat`，應只有 `docs/usage.md`，1 行新增、1 行刪除。沒有輸出就是第 1 項沒有生效，停下來回報，不要提交。
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd commit -am 'D-205: 補上 usage 說明（試跑）'`
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
