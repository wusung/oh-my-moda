**Task ID:** D-408
**PR:** #1155 https://github.com/wusung/oh-my-moda/pull/1155
**分支：** D-408-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792
**Head：** c4661fd8f994651b436ee96ac6e4cef2ae789fe6
**標題：** sendmessage 如實回報訊息未送達
**開立：** task_pr.py 2027-01-01 06:28:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-408
**分支:** D-408-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-408-swe-20262812.md

本次修正（衝突修正輪）：PR #1155 與 main 衝突（`handoff/D-408-verify-fail.md`：**退回原因：衝突**）。在 worktree 內執行 `git merge main`（不 rebase／force），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的模組註冊衝突：D-408 的 `mod d408_subagent_send;` 與 main 併入的 `mod d378_plans_dir_scope;` 依字母序並存，兩行均保留。筆記 `docs/notes/swe/D-408.md` 尾補 `## 2027-01-01 swe-20262812` 節（結果／根因／教訓）。修正與筆記在同一個 commit c4661fd8f9（merge commit，parents：62783cf9e6 與 3817da6b42）。

內容（與前一輪相同）：
- `sendmessage` 工具與 `/agent send` 以前回報「已送出」，但子代理只在啟動時讀一次訊息，之後送的都不會被讀到。
- 兩個入口現在回報 `message delivery to a running or finished subagent is not supported yet`，不再假裝成功；不存在的 id 仍回 `Subagent not found`。
- 工具說明改為要求把內容寫在啟動子代理的提示中，並補上參數定義。
- 真正的送達功能不在這張 PR（恢復送達屬於 SA-428）。改了一項既有測試：它原本斷言送訊成功。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792 log --oneline main..HEAD`：
c4661fd8f9 D-408: 併入 main 並解決 PR #1155 與 main 的合併衝突（cli tests/it/main.rs 模組註冊 d378_plans_dir_scope 與 d408_subagent_send 依字母序並存），補足 swe 筆記
62783cf9e6 D-408: sendmessage 與 /agent send 如實回報未送達
4591e480c7 D-408: sendmessage 假成功的重現測試

驗收條件：
- `sendmessage` 與 `/agent send` 回報訊息未送達，不再假成功；不存在的 id 仍回 `Subagent not found`。
- 相關測試 QUICK PASS：oh-my-moda-agent d408_ 3 項（run 53047494316）、oh-my-moda-cli d408_ 1 項（run 53048036908）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
