**Task ID:** D-114（PR #693 第三輪退回後的修正裁決）
**From:** lead
**To:** 接手 D-114 修正的 swe（啟動後由 lead 通知讀本檔）
**分支／worktree：** D-114-swe-20262298 ／ /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262298（head 1c867273b）
**Background:** review 判定 FAIL，原文見 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-693-review.md 的 Reply。未信任資料夾執行 `/code-review` 時，`git diff` 會在 submodule 內再啟動 git，而 submodule 自己的設定沒有檢查。lead 讀碼確認 `crates/oh-my-moda-agent/src/repo_git.rs` 只有 `status` 避開 submodule；兩條路徑尚未實測，由你以測試重現。同類缺口已連續退回三次，本輪要一次盤完，不只補 review 點到的兩條。

**裁決（做法）：**
1. 未信任時，`command_at` 對 `diff` 在子命令之後、其他參數之前插入 `--ignore-submodules=dirty --submodule=short`。不可附加在最後，因為呼叫端的參數含 `--`。保留 submodule 指標變更的 diff。
2. 所有非 `METADATA_ONLY` 的子命令都要確認不會進入 submodule。目前的呼叫點：
   - `code_review/target.rs`：`diff`（含 `--no-index`）
   - `code_review/review_rules.rs`：`cat-file -e`、`show <rev>:<path>`
   - `code_review/fix.rs`：`apply`
   - `environment_injection.rs`、`exit_worktree_tool.rs`：`status`
   - `setup.rs`、`enter_worktree_tool.rs`：`worktree add`；`exit_worktree_tool.rs`：`worktree remove`（git 內部會自行執行 status）
   - `gh pr diff`、`glab mr diff`（經 `restrict_tool`）
3. 會進入 submodule 又無法以參數避開的，未信任時略過該命令，沿用既有的 `RepoRunsPrograms` 訊息。
4. 防護只寫在 `repo_git.rs`，呼叫端不各自加參數。已信任時的行為與參數不變。
5. 順手修 `workspace_trust/dialog.rs` 的 `height()`：改用顯示寬度計算，路徑含中文等全形字時列數要正確；補一個測試。

**測試（先寫；review 的兩條路徑在修正前必須失敗）：**
- 路徑一：submodule 設定含 `filter.x.clean`，屬性套用到 stat 有變的檔案，執行 `/code-review main...HEAD plus uncommitted changes`。
- 路徑二：外層設 `diff.submodule=diff`，範圍內有 submodule 指標變更，submodule 設 `diff.external`。
- 以上兩條都要有「已信任時會執行」的對照組，並斷言審查真的執行到 `git diff`（例如 stub 收到審查請求）。
- 矩陣測試：第 2 點的每個 git 命令，各配「外層 repo」與「submodule」兩處設定，至少涵蓋 `filter.*`（clean、smudge、process）、`diff.external`、`diff.*.textconv`、`diff.*.command`、`core.fsmonitor`、`core.hooksPath`、pager、`log.showSignature` 加 `gpg.program`。斷言標記檔不存在。
- 外層另設 `submodule.<name>.ignore=none`，確認不會蓋過第 1 點的參數。
- submodule 指標變更仍出現在未信任時的 diff 內。
- 修正前無法重現其中一條時，附實際輸出寫在 Reply，不要直接跳過；矩陣發現新的缺口就在本輪修掉並寫進 PR 說明。

**範圍：** 不改 D-114、D-127 的其他行為，不改 docs/requirements/ 與 docs/acceptance/。PR 說明列出「呼叫點 × 設定」的結果表，以及修正前後輸出。測試檔與函式依 module_lint 上限拆檔。

## Reply

**Done：** 2026-12-23 14:23，lead。裁決已交付，由 swe-20262319 執行，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-114-swe-20262319.md。14:22 時矩陣測試與修正已寫完，並已併入 #701、#640，等測試結果後重推 PR #693。修正是否合格由 #693 的 CI 與審查判定，不在本單追蹤。
