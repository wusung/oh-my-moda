# SA-329-6（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-329 第六步：模型產生的提示不展開 `@路徑`（REQ-301 FR-301-09）。接續 SA-329-5-swe-ommd 的 8e7e6ba1b。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd`（分支 `SA-329-6-swe-ommd`，已建好）。

## 需求
- 每個回合帶上 `typed`：訊息是不是使用者寫的。只有使用者寫的訊息展開 `@路徑`。
- `/goal` 自動續行與背景工作 check-in 的提示不展開。
- 失敗重試、因排隊訊息而延後的回合，沿用原本的 `typed`。
- `-p`、互動輸入、`/goal` 的第一回合照常展開。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/tests/sa329_typed_only.rs`
```
//! SA-329（REQ-301 FR-301-09）：只展開使用者寫的 `@路徑`；模型產生的提示不展開。
use futures::Stream;
use oh_my_moda_agent::Agent;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 記下收到的請求。
struct Capture(Arc<Mutex<Vec<String>>>);

#[async_trait::async_trait]
impl Model for Capture {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        self.0.lock().unwrap().push(prompt.to_string());
        Ok(Generation { thinking: Vec::new(), usage: None, text: "ok".into(), tool_calls: Vec::new() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("this test does not stream")
    }
}

#[tokio::test]
async fn generated_prompts_do_not_read_files() {
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: 本測試檔只有一個測試，沒有其他執行緒讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", dir.path());
        std::env::set_var("OMMD_MEMORY_DIR", dir.path().join("memory"));
    }
    let file = dir.path().join("a.txt");
    std::fs::write(&file, "alpha body").unwrap();
    let prompt = format!("see @{}", file.display());
    let sent = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::new(Arc::new(Capture(sent.clone())), Arc::new(Default::default()));

    agent.run_prompts(vec![prompt.clone()], None, false).await.unwrap();
    agent.run(prompt.clone(), None).await.unwrap();
    agent.run_prompts(vec![prompt], None, true).await.unwrap();
    let attached: Vec<bool> = sent.lock().unwrap().iter().map(|request| request.contains("alpha body")).collect();
    assert_eq!(attached, [false, false, true]);
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（1 處，用 Edit）

1. 舊：
```
    async fn run_prompts(
```
新：
```
    /// 同 [`Self::run_messages`]；`expand_mentions` 為否時不展開 `@路徑`，用於模型產生的提示。
    pub async fn run_prompts(
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/turn_interrupt.rs`（2 處，用 Edit）

1. 舊：
```
/// 以可中斷方式執行一次 agent turn（`prompts` 為這個回合的使用者訊息）；中斷時回傳 `TurnInterrupted` 錯誤。
pub async fn run_agent_turn(
    agent: &Agent,
    prompts: Vec<String>,
```
新：
```
/// 以可中斷方式執行一次 agent turn（`prompts` 為這個回合的使用者訊息）；中斷時回傳 `TurnInterrupted` 錯誤。
/// `typed` 表示訊息由使用者寫成；只有這種訊息會展開 `@路徑`。
pub async fn run_agent_turn(
    agent: &Agent,
    prompts: Vec<String>,
    typed: bool,
```

2. 舊：
```
agent.run_messages(prompts, None)
```
新：
```
agent.run_prompts(prompts, None, typed)
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（1 處，用 Edit）

1. 舊：
```
run_agent_turn(&print_agent, vec![prompt_text], oh
```
新：
```
run_agent_turn(&print_agent, vec![prompt_text], true, oh
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs`（11 處，用 Edit）

1. 舊：
```
    /// 已決定開下一回合。
    Run(Vec<String>),
```
新：
```
    /// 已決定開下一回合；`typed` 見 [`turn`]。
    Run { prompts: Vec<String>, typed: bool },
```

2. 舊：
```
    turn_status::begin();
    turn(agent, prompts).await
}

async fn turn(agent: &Arc<Mutex<Agent>>, prompts: Vec<String>) -> anyhow::Result<String> {
```
新：
```
    turn_status::begin();
    turn(agent, prompts, true).await
}

/// `typed` 為否表示提示由評估模型產生，不展開其中的 `@路徑`（FR-301-09）。
async fn turn(agent: &Arc<Mutex<Agent>>, prompts: Vec<String>, typed: bool) -> anyhow::Result<String> {
```

3. 舊：
```
run_agent_turn(&guard, prompts, session_key()
```
新：
```
run_agent_turn(&guard, prompts, typed, session_key()
```

4. 舊：
```
turn(agent, vec![prompt.clone()]).await
```
新：
```
turn(agent, vec![prompt.clone()], true).await
```

5. 舊：
```
    let next = settle(agent, &prompts, result).await;
    advance(agent, prompts, next).await;
```
新：
```
    let next = settle(agent, &prompts, result).await;
    advance(agent, prompts, true, next).await;
```

6. 舊：
```
    let (prompts, next) = match work {
        Deferred::Evaluate { said, answer } => (Vec::new(), after_success(agent, &said, &answer).await),
        Deferred::Run(prompts) => (prompts, Next::Retry),
    };
```
新：
```
    let (prompts, typed, next) = match work {
        Deferred::Evaluate { said, answer } => (Vec::new(), false, after_success(agent, &said, &answer).await),
        Deferred::Run { prompts, typed } => (prompts, typed, Next::Retry),
    };
```

7. 舊：
```
    if !matches!(next, Next::Done) {
        advance(agent, prompts, next).await;
```
新：
```
    if !matches!(next, Next::Done) {
        advance(agent, prompts, typed, next).await;
```

8. 舊：
```
async fn advance(agent: &Arc<Mutex<Agent>>, mut prompts: Vec<String>, mut next: Next) {
```
新：
```
async fn advance(agent: &Arc<Mutex<Agent>>, mut prompts: Vec<String>, mut typed: bool, mut next: Next) {
```

9. 舊：
```
            Next::Continue(p) => prompts = vec![p],
```
新：
```
            Next::Continue(p) => (prompts, typed) = (vec![p], false),
```

10. 舊：
```
defer(Deferred::Run(prompts));
```
新：
```
defer(Deferred::Run { prompts, typed });
```

11. 舊：
```
turn(agent, prompts.clone()).await;
```
新：
```
turn(agent, prompts.clone(), typed).await;
```

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd commit -m 'SA-329: 模型產生的提示不展開 @路徑（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-6-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
c747002a7

第 4 項原始輸出：
- `git status --short`：無輸出（乾淨）
- `git show --stat HEAD`：
```
commit c747002a7f74824c6876828bc689b2232802d520
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 18:40:25 2026 +0800

    SA-329: 模型產生的提示不展開 @路徑（試跑）

 oh-my-moda/crates/oh-my-moda-agent/src/agent.rs    |  3 +-
 oh-my-moda/crates/oh-my-moda-agent/tests/sa329_typed_only.rs | 47 ++++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs       |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs  | 28 ++++++-------
 oh-my-moda/crates/oh-my-moda-cli/src/turn_interrupt.rs         |  4 +-
 5 files changed, 67 insertions(+), 17 deletions(-)
```

測試：未跑測試（handoff 規則禁止跑 cargo）

## 退回修正 1
`goal_loop.rs` 少了兩處：`drive` 呼叫 `advance` 時漏了參數 `true`（會編譯失敗），`turn` 前面漏了一行註解。依序完成 M1 到 M4，指令逐字照抄。

M1 修正，用 Bash 執行：
```
perl -pi -e 's/advance[(]agent, prompts, next[)]/advance(agent, prompts, true, next)/; $_ = q{/// `typed` 為否表示提示由評估模型產生，不展開其中的 `@路徑`（FR-301-09）。} . $/ . $_ if index($_, q{async fn turn(}) == 0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs
```
M2 核對，用 Bash 執行 `sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs`，必須是：
```
4e90c9f90fb549c56ad850bb4db197b097b7253da05fb3dabb614770c8c0b0f5
```
不同就停下來回報，不要自行改檔，不要提交。

M3 提交，用 Bash 執行：
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd commit -m 'SA-329: 補回漏掉的參數與註解（試跑）' -- oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd status --short
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-6-swe-ommd log -1 --format=%H
```
M4 用 Edit tool 把本檔最後一行 `FIX1-PENDING` 換成 M3 的 commit hash 與「未跑測試」。

（OMMD-WATCH 代寫：ommd 提交後模型端點持續回 429 與讀取逾時，沒有寫回報。）
commit 2658ab05b，`git status --short` 沒有輸出；5 檔與設計版逐檔相同。
測試：未跑測試（設計版 cargo check 0 錯誤）。
