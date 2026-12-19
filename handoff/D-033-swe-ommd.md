# D-033-swe-ommd（試跑）

**Task ID:** D-033
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-033-swe-ommd/oh-my-moda
**Branch:** D-033-swe-ommd（從 main ad44f6842 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。（正式修復另由 swe-20261889 執行，本單可與其重複。）

## 任務

`crates/oh-my-moda-model/src/anthropic.rs:231` 的 reqwest client 設了 `.timeout(Duration::from_secs(30))` 總逾時，模型回應超過 30 秒即被切斷（auto-mode critique 一律 30 秒後 request failed；串流超過 30 秒也有風險）。

- 來源：backlog D-033（In Progress／High）
- PM 裁決修法：改用 `connect_timeout` ＋ `read_timeout`，**不設總逾時**。

## 驗收條件

- AC-1：`anthropic.rs` 的 client builder 不再呼叫 `.timeout(...)`；改設 `.connect_timeout(...)` 與 `.read_timeout(...)`（數值自訂，於 commit 訊息說明理由）。
- AC-2：`:284` 一帶既有的 `tokio::time::timeout` 包裝若同樣造成總時長上限，評估並說明是否一併調整（只說明亦可）。
- AC-3：只改 `oh-my-moda-model` crate；`cargo check -p oh-my-moda-model` 與 `cargo test -p oh-my-moda-model` 通過（貼結果）。
- AC-4：commit 到 `D-033-swe-ommd` 分支，commit 訊息以 `D-033:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
