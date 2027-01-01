**Task ID:** D-406
**PR:** #1163 https://github.com/wusung/oh-my-moda/pull/1163
**分支：** D-406-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775
**Head：** a01c1fa9a4473ccc3a2520d20a27e44c06194575
**標題：** PreToolUse hook 回 defer 於 -p 與無終端機執行時拒絕該工具
**開立：** task_pr.py 2027-01-01 11:47:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-406
**分支:** D-406-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-406-swe-20262884.md

PreToolUse hook 回 `defer`（要求暫停這次工具呼叫）時，ommd 以前當成沒有決定。在 `bypassPermissions` 或有 allow 規則時，hook 要求暫停的工具會直接執行。

- `-p` 與沒有終端機的執行（管線輸入、`--bg`、遠端控制，含子代理）：拒絕該工具，allow 規則與 `bypassPermissions` 也不執行。拒絕訊息固定，不含 hook 的理由與工具參數。
- 有終端機的互動模式：忽略 `defer`、顯示警告，照一般權限流程，與 Claude Code 相同。
- `-p` 同一回合有多個呼叫時，Claude Code 會忽略 `defer`；這裡先拒絕，待 SA-169 實作暫停與恢復後改回。

這是行為變更：原本會執行的工具改為拒絕。

本次修正（重推 PR #1163，對應 D-406-verify-fail.md 兩段退回）：
1. `git merge main`（分支頭未併入 main，PR 與 main 衝突）：解決唯一衝突 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`，依字母序保留 `d378_plans_dir_scope`、`d406_defer_refused`、`d420_session_start_long` 與 `sa369_catalog` 四個 mod 宣告。
2. `handoff/` 與 main 內容完全相同（`git diff main HEAD -- handoff/` 為空）：task PR 不得改 handoff/，消除 merge-guard FAIL。
3. `docs/notes/swe/D-406.md` 補本輪筆記（## 2027-01-01 swe-20262884：結果、根因、教訓）。
4. `docs/usage.md` 更新 `"defer"` 說明：`-p` 與沒有終端機的執行拒絕該工具，allow 規則與 `bypassPermissions` 也不執行；有終端機的互動模式忽略它、顯示警告（v0.12.0 起，尚未出版）。

`git log --oneline main..HEAD`:
a01c1fa9a4 D-406: 修正 PR #1163 合併衝突與 merge-guard FAIL
38b8441fdd D-406:  handoff/ 與 main 完全一致，消除 merge-guard handoff 規則
6d31c06b4c D-406:  handoff/ 與 main 內容完全一致，消除 merge-guard handoff 規則
f5d075e3cb D-406: 併入 main 並解決 PR #1163 合併衝突；handoff/ 與 main 相同；補 D-406 筆記
2ba1d60a6a D-406: 還原 handoff/ 並將 main 併入本分支，解決 PR #1163 合併衝突與 merge-guard FAIL
c8d5bee2b1 Revert "Merge branch 'main' into D-406-swe-20262775"
0d276cd84e Merge branch 'TESTLIST-anchors' into D-406-swe-20262775
a7a1300015 Merge branch 'main' into D-406-swe-20262775
a068a601d8 D-406: 解決與 main 的合併衝突（tests/it/main.rs 模組登記）
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
450ceb6cb5 D-406: 測試改用 --permission-mode bypassPermissions
a84728e363 D-406: remote 標記不從設定檔讀取
e4ca4fac99 D-406: 沒有終端機的執行與遠端控制也拒絕 defer
9d0c959def D-406: -p 下 PreToolUse hook 回 defer 時拒絕該工具
0a18587e42 D-406: 測試 -p 下 hook 回 defer（修正前預期失敗）

改了哪些檔（與 main 比較）：
- docs/notes/swe/D-406.md：補 swe-20262884 輪筆記
- docs/usage.md：更新 defer 行為說明（v0.12.0 起，尚未出版）
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/pre_tool_hook.rs：headless/remote/非終端機時設 prepared.denied（固定訊息）
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/pre_tool_hook/tests.rs：補單元測試
- oh-my-moda/crates/oh-my-moda-agent/src/remote_control/host_tools.rs：remote 標記加 #[serde(skip)]
- oh-my-moda/crates/oh-my-moda-agent/src/remote_control/host_tools/tests.rs：only_ask 執行後 permissions.remote 為真
- oh-my-moda/crates/oh-my-moda-cli/src/settings/permissions_settings.rs：remote 加 #[serde(skip)]
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d406_defer_refused.rs：d406_ 整合測試
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：登記 d406_defer_refused（依字母序）

驗收條件：
- PR #1163 與 main 可合併（merge-guard、衝突檢查通過）：`git diff main HEAD -- handoff/` 為空。
- quick_test.py test oh-my-moda-cli d406_：QUICK PASS，https://github.com/wusung/oh-my-moda/actions/runs/53083843439（6 passed, 0 failed）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
