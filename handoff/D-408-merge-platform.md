**Task ID:** D-408
**PR:** #1155 https://github.com/wusung/oh-my-moda/pull/1155
**分支：** D-408-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792
**Head：** 1004f5bcf4e03950b7bfbdd7dc4170c21e0aa9a4
**標題：** sendmessage 如實回報訊息未送達
**開立：** task_pr.py 2027-01-01 17:35:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-408（PR 檢查沒過，修正：衝突修正輪）
**分支:** D-408-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-408-swe-20262857.md

本次修正（衝突修正輪）：PR #1155 與 main 衝突（`handoff/D-408-verify-fail.md`：**退回原因：衝突**）。在 worktree 內執行 `git merge main`（不 rebase／force），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的模組註冊衝突：D-408 的 `mod d408_subagent_send;` 與 main 併入的 `mod d378_plans_dir_scope;`、`mod d420_session_start_long;` 三行依字母序並存，均保留。筆記 `docs/notes/swe/D-408.md` 尾補 `## 2027-01-01 swe-20262940` 節（結果／根因／教訓）。修正與筆記在同一個 commit。

內容（與前一輪相同）：
- `sendmessage` 工具與 `/agent send` 以前回報「已送出」，但子代理只在啟動時讀一次訊息，之後送的都不會被讀到。
- 兩個入口現在回報 `message delivery to a running or finished subagent is not supported yet`，不再假裝成功；不存在的 id 仍回 `Subagent not found`。
- 工具說明改為要求把內容寫在啟動子代理的提示中，並補上參數定義。
- 真正的送達功能不在這張 PR（恢復送達屬於 SA-428）。改了一項既有測試：它原本斷言送訊成功。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792 log --oneline main..HEAD`：
1004f5bcf4 Merge branch 'main' into D-408-swe-20262792
371461f105 D-408: 併入最新 main 並解決 PR #1155 與 main 的合併衝突（oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs 模組註冊 d378_plans_dir_scope、d408_subagent_send 與 d420_session_start_long 依字母序並存），補足 swe 筆記
8e8341cb16 Merge branch 'main' into D-408-swe-20262792
0f0c18a4f3 D-408: 併入 main 並解決 PR #1155 與 main 的合併衝突（oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs 模組註冊 d378_plans_dir_scope、d408_subagent_send 與 d420_session_start_long 依字母序並存），補足 swe 筆記
c4661fd8f9 D-408: 併入 main 並解決 PR #1155 與 main 的合併衝突（cli tests/it/main.rs 模組註冊 d378_plans_dir_scope 與 d408_subagent_send 依字母序並存），補足 swe 筆記
62783cf9e6 D-408: sendmessage 與 /agent send 如實回報未送達
4591e480c7 D-408: sendmessage 假成功的重現測試

驗收條件：
- `sendmessage` 與 `/agent send` 回報訊息未送達，不再假成功；不存在的 id 仍回 `Subagent not found`。
- 相關測試 QUICK PASS：oh-my-moda-agent d408_ 3 項（run 53119464922、QUICK PASS）、oh-my-moda-cli d408_ 1 項（run 53119800451、QUICK PASS）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1155 51e15c1661d5aa4984391ee0cb8d93f6659fd78e（pr_merge.py）
