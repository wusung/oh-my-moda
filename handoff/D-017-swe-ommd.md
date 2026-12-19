# D-017-swe-ommd（試跑）

**Task ID:** D-017
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd/oh-my-moda
**Branch:** D-017-swe-ommd（從 main 27be9aea0 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 任務

修正偶發測試失敗 `skills::tests::execute_script_skill_passes_args`：
寫入 script 後立即 spawn，偶發 `Text file busy (os error 26)`（ETXTBSY，寫入 fd 尚未關閉與 exec 的競態）。

- 測試位置：`crates/oh-my-moda-agent/src/skills/tests.rs:55`
- 來源：backlog D-017（Pending／Low）

## 建議修法（擇一，PM 裁決原文）

1. 測試內於 spawn 前明確關閉寫入 fd（drop file handle）並 `sync_all()`；或
2. 改用 tempdir 寫入＋persist 後再執行；或
3. 明確標註 retry（最後手段）。

## 驗收條件

- AC-1：測試寫入 script 後，寫入 handle 在 spawn 前已關閉（程式碼可見 drop／scope 結束或 `sync_all`）。
- AC-2：`cargo test -p oh-my-moda-agent execute_script_skill_passes_args` 連跑 20 次全數通過（貼指令與結果）。
- AC-3：只改測試檔（`skills/tests.rs` 或其 helper），不動 `skills.rs` 實作行為。
- AC-4：`cargo check --workspace` 通過；commit 到 `D-017-swe-ommd` 分支。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
