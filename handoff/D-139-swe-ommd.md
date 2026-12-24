# D-139（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-139：互動模式 `/code-review` 審查期間顯示進行中與已耗時間，完成通知的 usage 附上 token 數（REQ-276 FR-276-11）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd`（分支 `D-139-swe-ommd`，已建好）。

## 需求
- 底部模式列在審查期間顯示 `◯ /code-review 5s`，閒置時也會更新，完成後消失；多個審查以 ` · ` 分隔。
- `<task-notification>` 的 usage 加上 `subagent_tokens`（端點沒有回報用量時省略）與 `tool_uses`。
- 新資料接在兩個空白之後，不改變模式列前段的格式。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 9 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/code_review/metered.rs`
```
//! D-139：累計一次審查的 token 數。審查只呼叫 `generate`，不使用工具。

use oh_my_moda_model::Model;
use oh_my_moda_model::traits::{Generation, GenerationChunk};
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

/// 包裝審查使用的模型；clone 共用同一份累計。
#[derive(Clone)]
pub(super) struct Metered {
    inner: Arc<dyn Model>,
    tokens: Arc<Mutex<Option<u64>>>,
}

impl Metered {
    pub(super) fn new(inner: Arc<dyn Model>) -> Self {
        Self { inner, tokens: Arc::default() }
    }

    /// 輸入與輸出 token 的合計；端點從未回報用量時為 `None`。
    pub(super) fn tokens(&self) -> Option<u64> {
        *self.tokens.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait::async_trait]
impl Model for Metered {
    async fn generate(&self, prompt: &str, tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        let generation = self.inner.generate(prompt, tools).await?;
        if let Some(usage) = generation.usage {
            let mut tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
            *tokens = Some(tokens.unwrap_or(0) + usage.input_tokens + usage.output_tokens);
        }
        Ok(generation)
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        self.inner.stream(prompt, tools).await
    }
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/code_review.rs`（1 處，用 Edit）

1. 舊：
```
pub mod level;
```
新：
```
pub mod level;
mod metered;
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/code_review/background.rs`（11 處，用 Edit）

1. 舊：
```
use super::git::ReviewEnv;
```
新：
```
use super::git::ReviewEnv;
use super::metered::Metered;
```

2. 舊：
```
    pub elapsed: Duration,
```
新：
```
    pub elapsed: Duration,
    /// 審查用掉的 token；端點沒有回報用量時為 `None`（D-139）。
    pub tokens: Option<u64>,
```

3. 舊：
```
<usage><duration_ms>
```
新：
```
<usage>{tokens}<tool_uses>0</tool_uses><duration_ms>
```

4. 舊：
```
            ms = self.elapsed.as_millis(),
```
新：
```
            tokens = self.tokens.map(|n| format!("<subagent_tokens>{n}</subagent_tokens>")).unwrap_or_default(),
            ms = self.elapsed.as_millis(),
```

5. 舊：
```
    running: usize,
```
新：
```
    running: usize,
    /// 執行中的審查：識別碼、命令名、開始時間（依開始順序）。
    active: Vec<(String, String, Instant)>,
```

6. 舊：
```
        let (task_id, conversation) = {
```
新：
```
        let begun = Instant::now();
        let (task_id, conversation) = {
```

7. 舊：
```
            (format!("{}-{}", command.trim_start_matches('/'), state.started), state.conversation)
```
新：
```
            let task_id = format!("{}-{}", command.trim_start_matches('/'), state.started);
            state.active.push((task_id.clone(), command.clone(), begun));
            (task_id, state.conversation)
```

8. 舊：
```
        let begun = Instant::now();
        let review = tokio::spawn(async move {
```
新：
```
        let metered = Metered::new(model);
        let model: Arc<dyn Model> = Arc::new(metered.clone());
        let review = tokio::spawn(async move {
```

9. 舊：
```
let note = Notification { task_id, command, result, elapsed: begun.elapsed(), detached: false };
```
新：
```
let (elapsed, tokens) = (begun.elapsed(), metered.tokens());
            let note = Notification { task_id, command, result, elapsed, tokens, detached: false };
```

10. 舊：
```
        state.running -= 1;
```
新：
```
        state.running -= 1;
        state.active.retain(|(id, ..)| *id != notification.task_id);
```

11. 舊：
```
    /// 是否有尚未取出的完成通知。
```
新：
```
    /// 底部模式列的內容，例：`◯ /code-review 5s`；沒有執行中的審查時為 `None`。
    pub fn progress(&self) -> Option<String> {
        let state = self.lock();
        let each: Vec<_> = state.active.iter().map(|(_, name, at)| format!("{name} {}", format_elapsed(at.elapsed()))).collect();
        (!each.is_empty()).then(|| format!("◯ {}", each.join(" · ")))
    }

    /// 是否有尚未取出的完成通知。
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/code_review/background/tests.rs`（3 處，用 Edit）

1. 舊：
```
        elapsed: Duration::from_secs(secs),
```
新：
```
        elapsed: Duration::from_secs(secs),
        tokens: Some(1234),
```

2. 舊：
```
    assert!(p.contains("<duration_ms>2000</duration_ms>"), "{p}");
```
新：
```
    let usage = "<usage><subagent_tokens>1234</subagent_tokens><tool_uses>0</tool_uses><duration_ms>2000</duration_ms></usage>";
    assert!(p.contains(usage), "{p}");
    let unknown = Notification { tokens: None, ..note(Ok("x"), 2) }.to_prompt();
    assert!(unknown.contains("<usage><tool_uses>0</tool_uses>"), "{unknown}");
```

3. 舊：
```
#[test]
fn wait_ready_returns
```
新：
```
/// D-139：執行中的審查依序列出，完成的移除。
#[test]
fn progress_lists_running_reviews() {
    let reviews = BackgroundReviews::default();
    assert_eq!(reviews.progress(), None);
    let begun = Instant::now() - Duration::from_secs(65);
    for (id, name) in [("code-review-1", "/code-review"), ("review-2", "/review")] {
        reviews.lock().running += 1;
        reviews.lock().active.push((id.into(), name.into(), begun));
    }
    assert_eq!(reviews.progress().as_deref(), Some("◯ /code-review 1m 5s · /review 1m 5s"));
    reviews.finish(note(Ok("x"), 1), 0);
    assert_eq!(reviews.progress().as_deref(), Some("◯ /review 1m 5s"));
}

#[test]
fn wait_ready_returns
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/mode_line.rs`（4 處，用 Edit）

1. 舊：
```
use oh_my_moda_agent::plan_mode::PlanModeState;
```
新：
```
use oh_my_moda_agent::code_review::background::BackgroundReviews;
use oh_my_moda_agent::plan_mode::PlanModeState;
```

2. 舊：
```
    agents: Arc<SubagentManager>,
    /// 接在
```
新：
```
    agents: Arc<SubagentManager>,
    /// 執行中的背景審查與耗時（D-139）。
    reviews: BackgroundReviews,
    /// 接在
```

3. 舊：
```
pub fn track(mode: PlanModeState, agents: Arc<SubagentManager>, goal: Option<String>) -> String {
    let source = Source { mode, agents, goal };
```
新：
```
pub fn track(mode: PlanModeState, agents: Arc<SubagentManager>, reviews: BackgroundReviews, goal: Option<String>) -> String {
    let source = Source { mode, agents, reviews, goal };
```

4. 舊：
```
        if let Some(goal) = &self.goal {
            row.push_str("  ");
            row.push_str(goal);
        }
```
新：
```
        for part in self.reviews.progress().iter().chain(&self.goal) {
            row.push_str("  ");
            row.push_str(part);
        }
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_command.rs`（3 處，用 Edit）

1. 舊：
```
use oh_my_moda_agent::Agent;
```
新：
```
use oh_my_moda_agent::Agent;
use oh_my_moda_agent::code_review::background::BackgroundReviews;
```

2. 舊：
```
pub fn repl_bottom_prompt(agent: &std::sync::Arc<std::sync::Mutex<Agent>>, name: Option<&str>, initial: bool) {
```
新：
```
pub fn repl_bottom_prompt(
    agent: &std::sync::Arc<std::sync::Mutex<Agent>>,
    reviews: &BackgroundReviews,
    name: Option<&str>,
    initial: bool,
) {
```

3. 舊：
```
track(mode, agents, goal_status(agent))
```
新：
```
track(mode, agents, reviews.clone(), goal_status(agent))
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（1 處，用 Edit）

1. 舊：
```
repl_bottom_prompt(&agent, current.shown_name()
```
新：
```
repl_bottom_prompt(&agent, &slash_handler.background_reviews, current.shown_name()
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d088_background_review.rs`（3 處，用 Edit）

1. 舊：
```
    fn spawn(cmd: Command) -> Self {
        let (master, slave) = pty::open(None);
```
新：
```
    fn spawn(cmd: Command) -> Self {
        Self::sized(cmd, None)
    }

    fn sized(cmd: Command, size: Option<(u16, u16)>) -> Self {
        let (master, slave) = pty::open(size);
```

2. 舊：
```
    assert!(requests[1].contains("<status>completed
```
新：
```
    assert!(requests[1].contains("<subagent_tokens>"), "{}", requests[1]);
    assert!(requests[1].contains("<status>completed
```

3. 舊：
```
/// 管線輸入在審查完成前
```
新：
```
/// D-139：審查期間模式列顯示審查與遞增的耗時，閒置時也會更新；完成後消失。
#[test]
fn mode_line_shows_the_running_review() {
    let root = tempfile::tempdir().unwrap();
    let (port, stub) = start_stub();
    let mut pty = Pty::sized(ommd(root.path(), port), Some((120, 30)));
    let mode = "(shift+tab to cycle)";
    let row = format!("{mode}  ◯ /code-review ");
    pty.wait_for(mode);
    pty.send(&format!("/code-review{}", char::from(13)));
    pty.wait_until("審查請求", || *stub.review_seen.lock().unwrap());
    let seconds = || {
        let text = pty.text();
        let shown = text.rsplit_once(&row)?.1.split_once('s')?.0.parse::<u64>().ok();
        shown
    };
    pty.wait_until("第一次耗時", || seconds().is_some());
    let first = seconds().unwrap();
    pty.wait_until("耗時增加", || seconds().is_some_and(|now| now > first));

    stub.release();
    pty.wait_for("REPLY-TO-NOTIFICATION");
    pty.wait_until("審查從模式列消失", || {
        let text = pty.text();
        text.rfind(mode) > text.rfind(&row)
    });
}

/// 管線輸入在審查完成前
```

## 步驟 9：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's#^(- 送出後立即回到提示列，.*也一樣。)$#$1底部的模式列會顯示執行中的審查與已耗時間，例如 `◯ /code-review 5s`，完成後消失。#' /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 10：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd status --short`（應為 8 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd commit -m 'D-139: 審查期間顯示進度與 token 數（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd show --stat HEAD`（應為 9 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-139-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

commit a572eaa00882a2b1fe867f1594c2c95796929c2d

git status --short: （無輸出，乾淨）
git show --stat HEAD:
commit a572eaa00882a2b1fe867f1594c2c95796929c2d
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 13:59:39 2026 +0800

    D-139: 審查期間顯示進度與 token 數（試跑）

    docs/usage.md                                      |  2 +-
    .../crates/oh-my-moda-agent/src/code_review.rs     |  1 +
    .../oh-my-moda-agent/src/code_review/background.rs | 28 ++++++++++++--
    .../src/code_review/background/tests.rs            | 21 +++++++++-
    .../oh-my-moda-agent/src/code_review/metered.rs    | 45 ++++++++++++++++++++++
    .../oh-my-moda-cli/src/bottom_bar/mode_line.rs     | 11 ++++--
    .../oh-my-moda-cli/src/interactive.rs              | 2 +-
    .../oh-my-moda-cli/src/interactive/goal_command.rs | 10 ++++-
    .../oh-my-moda-cli/tests/d088_background_review.rs | 35 ++++++++++++++++-
    9 files changed, 141 insertions(+), 14 deletions(-)

測試：未跑測試（交接單規定試跑不執行 cargo，僅完成交付內容與自檢）。

修正 1 結果：
background.rs 刪除重複的 `let begun = Instant::now();`（第100行）。
sha256sum：1c23ecc3fd6e54068159ab88d0ed48cd1e15b774d076334760182a43e2f5e5c9（與預期相同）。
git add -A && git commit -m "D-139: 刪除重複的一行（試跑）"
commit 61627c14e D-139: 刪除重複的一行（試跑）

## 退回修正 1

`background.rs` 第 99、100 行是同一行 `let begun = Instant::now();`，多了一行。其他 8 個檔案都正確，不要動。

1. 刪除多的一行：
```
sed -i '100d' /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/code_review/background.rs
```
2. 核對校驗碼：
```
sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/code_review/background.rs
```
預期值：`1c23ecc3fd6e54068159ab88d0ed48cd1e15b774d076334760182a43e2f5e5c9`。**不同就停下來回報，不要自行改檔，不要提交。**
3. 相同才提交，並把輸出寫進 Reply 後面的「修正 1 結果」：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd add -A && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd commit -m "D-139: 刪除重複的一行（試跑）" && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-ommd log --oneline -1
```
