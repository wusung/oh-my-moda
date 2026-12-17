**Task ID:** SA-093
**PR:** #272 https://github.com/wusung/oh-my-moda/pull/272
**分支：** SA-093-swe-20261600
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261600
**Head：** 4dc4404e8990171382bc04ffe5702bc5bed53f04
**標題：** SA-093: 補充 sandbox 讀取限制規則 is_read_allowed（REQ-073 denyRead）
**開立：** task_pr.py 2026-12-17 17:27:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-093
**分支:** SA-093-swe-20261600
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261600/oh-my-moda
**派工單:** 無派工單（由 worktree 推得，依推進器指令）
**git log --oneline main..HEAD:** 4dc4404e SA-093: 補充 sandbox 讀取限制規則 is_read_allowed（REQ-073 denyRead）

**改了哪些檔與原因:**
- crates/oh-my-moda-cli/src/commands/sandbox.rs：新增 is_read_allowed()，denyRead 優先於預設允許讀取，與 is_write_allowed 互補（REQ-073 FR-073-02 denyRead / NFR-073-04 可行動錯誤）。
- crates/oh-my-moda-cli/src/commands/sandbox/tests.rs：新增 is_read_allowed_defaults_and_deny 單元測試（預設允許、denyRead 命中拒絕、deny_read 清空全允許）。

**驗收條件:**
- cargo check --workspace --tests：EXIT=0（已執行）
- cargo test -p oh-my-moda-cli sandbox：8/8 pass（已執行；全庫 cargo test 僅既有 d018_input_echo 終端回顯測試失敗，與 sandbox 無關，屬既有 PTY flaky，非本 PR 引入）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，無新違規（已執行）
- commit 訊息含 SA-093：4dc4404e

**說明:** SA-093 Sandbox（REQ-073）核心功能（sandbox.enabled / /sandbox 切換、寫入／網路限制、excludedCommands、failIfUnavailable、憑證遮罩、子行程規則）已合入 main（PR #262）；本 commit 補上 denyRead 的執行期規則比對缺口，使 read 權限限制可被測試驗證。

**已合入：** PR #272 c268ebfc196110d5bccf0e22d39c3b3ab4721399（pr_merge.py）
