**Task ID:** MAIN-CI-fail-41b923d90cb2
**PR:** #226 https://github.com/wusung/oh-my-moda/pull/226
**分支：** MAIN-CI-fail-41b923d90cb2-swe-20261519
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519
**Head：** 0ed4190ff720d4f41b5a3320963fbfae08e2a905
**標題：** MAIN-CI-fail: args.rs 拆分子模組修復 lint 800 行上限
**開立：** task_pr.py 2026-12-16 22:10:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-CI-fail-41b923d90cb2
分支：MAIN-CI-fail-41b923d90cb2-swe-20261519
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-swe-20261519.md
git log --oneline main..HEAD：
0ed4190f MAIN-CI-fail: args.rs 拆分子模組修復 lint 800 行上限

退回原因（triage 驗收紀錄 handoff/MAIN-CI-fail-41b923d90cb2-verify-fail.md，分類「實作缺陷」，擋部署）：
PR #218（SA-089 purge）合入 main（merge commit 41b923d90cb2）後，crates/oh-my-moda-cli/src/args.rs 從 799 行增至 802 行，超過模組化 lint FILE_MAX=800；args.rs 未列於 scripts/module-baseline.json，屬新 lint 違規，CI lint job FAIL，擋下後續 PR（#221、#222）。

修正內容（純搬移，不夾帶行為改動；CI 測試清單與 main 相同；7 檔，+49/−31）：
- crates/oh-my-moda-cli/src/args.rs：移除 ForwardSubagentArgs、AgentPromptArgs 兩個 clap::Args 結構體（搬移至下列新檔），僅保留頂層 Args Parser 與 Commands enum 分派宣告；802 -> 773 行。
- crates/oh-my-moda-cli/src/commands/args/mod.rs（新）：commands/args 模組清單（字母序：agent_prompt、forward_subagent）。
- crates/oh-my-moda-cli/src/commands/args/agent_prompt.rs（新）：AgentPromptArgs 結構體（純搬移自 args.rs）。
- crates/oh-my-moda-cli/src/commands/args/forward_subagent.rs（新）：ForwardSubagentArgs 結構體（純搬移自 args.rs）。
- crates/oh-my-moda-cli/src/commands/mod.rs：新增 pub(crate) mod args;（字母序）。
- crates/oh-my-moda-cli/src/commands/agent_prompt.rs：增加 use crate::commands::args::agent_prompt::AgentPromptArgs; import。
- docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md（新）：2026-12-16 swe-20261519 MAIN-CI-fail 節（結果／根因／教訓）。

驗證（本機，步驟 5～7）：
- cargo check --workspace --tests：通過（無 error）。
- cargo test --workspace --no-fail-fast：全過（0 failed）。
- python3 -I scripts/py/module_lint.py --report：MODULE-LINT OK；args.rs 773 行 ≤ 800；無新違規（args.rs 不在 baseline，現在已符合上限；新檔皆遠小於上限）。

驗收條件：cargo check / cargo test 通過；module_lint --report 無新違規且 args.rs ≤ 800；CI lint job 由 GitHub Actions 最終判定。

分類：實作缺陷，非需求待釐清。只修本任務的問題（args.rs 行數超標），不寫測試報告／QA、不合併、不移除 worktree。

**已合入：** PR #226 06ff227338c4ceb45e8c8a66a49b6f97332e8d9c（pr_merge.py）

## 封存（lead，2026-12-16）

**事實核對：** 無本地 worktree（`ls oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2*` 無結果），無本地分支（`git branch --list '*MAIN-CI-fail-41b923d90cb2*'` 無結果）。main 上已有 PR #226 合併 commit `06ff2273`、修正 commit `0ed4190f`、合入收尾報告 `bdbd5879`、缺陷登錄 `57da9287`。**分支已合入 main，工作已完成，合併單過期。** backlog 中無 MAIN-CI-fail-41b923d90cb2 獨立入口（僅在 SA-088 行提及搶佔 swe 名額），無需動 backlog。

**裁決：** 作廢，移 handoff/archive/。未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）。


## 封存（lead，2026-12-17）— PR #236

**事實核對：** 無本地 worktree（`ls oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2*` 無結果），無本地分支（`git branch --list '*MAIN-CI-fail-41b923d90cb2*'` 無結果，僅 remotes/origin/ 三個分支，不操作遠端參照）。main 上已有 PR #232 合併 commit `c3ee2bda`、修正 commit `3ede35f8`（args.rs lint 缺陷已修正為 771 行 ≤ 800，module_lint MODULE-LINT OK）、PR #236 合併 commit `5bd236fb`、修正 commit `ca8e8f5a`（僅補寫 swe-20261538 筆記，無 crates/ 程式碼異動）、合入收尾報告 `4fbdeeac`。**分支已合入 main，工作已完成，合併單過期。** backlog 中無 MAIN-CI-fail-41b923d90cb2 獨立入口，無需動 backlog。

**裁決：** 作廢，移 handoff/archive/。未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）。**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md

**預計驗證方式：**
- 確認 handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md 存在（已作廢，含 PR #226 與 PR #236 兩段封存）
- 確認 git log --oneline main --grep 'MAIN-CI-fail-41b923d90cb2' 有輸出（3ede35f8 / 5ec8268e / ca8e8f5a / 5bd236fb / 4fbdeeac）
- 確認 git worktree list 不含 MAIN-CI-fail-41b923d90cb2-swe-20261538
- 確認本地不存在分支 MAIN-CI-fail-41b923d90cb2-swe-20261538（僅 remote，未操作）

## 封存（lead，2026-12-17）— PR #242

**事實核對：** 無本地 worktree（`ls oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2*` 無結果），無本地分支（`git branch --list '*MAIN-CI-fail-41b923d90cb2*'` 無結果，僅 remotes/origin/ 四個分支，不操作遠端參照）。main 上已有 PR #242 合併 commit `305bb0d6`、修正 commit `2a8e8691`（args.rs 超標缺陷已於 main 修正為 771 行 ≤ 800，本輪無程式碼異動，僅補寫 swe 筆記）、合入收尾報告 `895acfd8`。**分支已合入 main，工作已完成，合併單過期。** backlog 中無 MAIN-CI-fail-41b923d90cb2 獨立入口，無需動 backlog。

**裁決：** 作廢，移 handoff/archive/。未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）。**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md

**預計驗證方式：**
- 確認 handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md 存在（已作廢，含 PR #226、PR #236 與 PR #242 三段封存）
- 確認 git log --oneline main --grep 'MAIN-CI-fail-41b923d90cb2' 有輸出（2a8e8691 / 305bb0d6 / 895acfd8）
- 確認 git worktree list 不含 MAIN-CI-fail-41b923d90cb2-swe-20261548
- 確認本地不存在分支 MAIN-CI-fail-41b923d90cb2-swe-20261548（僅 remote，未操作）
