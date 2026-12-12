**Task ID:** SA-212
**PR:** #73 https://github.com/wusung/oh-my-moda/pull/73
**分支：** SA-212-swe-20261246
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-20261246
**Head：** 96f063e124947ea36bd63e34f6f26f8f7cef77c4
**標題：** SA-212 remote control client
**開立：** task_pr.py 2026-12-12 10:23:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-212
**分支:** SA-212-swe-20261246
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-20261246
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-swe-20261246.md

**純文件：** 是

## 改動與原因
`git log --oneline main..HEAD`：
96f063e1 SA-212: 標記已合入 main PR #6，任務結案（worktree 與 main 同步，無新程式碼變更）

本任務實作 `--remote-control-client <ADDR>` 遠端控制客戶端（REQ-208）：接受 host[:port] 位址，嘗試連接遠端控制伺服器，使用 `$OMMD_REMOTE_KEY` 驗證，連接/驗證失敗於 stderr 顯示錯誤。程式碼已完整實作於 main（commit 8e9e815c），透過 PR #6 已合併；本 worktree 與 main 同步，無新程式碼變更。此為純文件任務，無 crates/ 程式碼變更。

## 驗收條件（來自 REQ-208 / 分派單）
- FR-208-01：接受 `--remote-control-client <ADDR>`（host[:port]）
- FR-208-02：指定時嘗試連接遠端控制伺服器
- FR-208-03：使用 `$OMMD_REMOTE_KEY` 驗證
- FR-208-05：連接失敗/驗證失敗顯示錯誤訊息
- cargo check --workspace 通過（由 GitHub Actions 判定，未在本機執行）

SA-212 QA 已通過（`docs/acceptance/SA-212.md` ACCEPTANCE PASS，PM 判定 2026-12-09）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
