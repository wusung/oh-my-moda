**Task ID:** D-416
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，安全
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-<n>`（`<wt>`，分支 `D-416-swe-<n>`，從 main 建）

# 狀態列命令不受 managed `disableAllHooks`、`allowManagedHooksOnly` 限制

## 問題（POLICY-ENTRY-AUDIT B6 已重現；本次讀碼，未執行）

`config/src/settings/hook_policy.rs` 的 `apply`（約 156 行，迴圈 186 行）只清 `hooks`，不清 `statusline`。
驗收：REQ-167 FR-167-14（狀態列閘門，原誤編 FR-167-11）、AC-167-15。

## 裁決

| 情形 | 狀態列命令 |
|---|---|
| managed `disableAllHooks: true` | 全部不執行 |
| managed `allowManagedHooksOnly`，或非 managed `disableAllHooks` 合併後為 true | 只執行 managed 的 `statusLine`；未設則停用、不警告 |
| `--safe-mode` | 同上（`safe_mode.rs:12` 已做，不改） |
| `--bare` | **照常執行**（CC 實測；D-380 作廢） |

1. 在 `apply` 內處理。**陷阱：** `--bare` 時 `evaluate` 給的 hook 範圍是 ManagedOnly，直接沿用會停掉狀態列；狀態列須另以 `evaluate(&switches, &others, false)` 求範圍，再用 `runs(layer)` 清掉該層 `settings.statusline`。
2. 重讀路徑（`cli/src/statusline.rs:131` `Settings::load()`）走同一載入流程，不另寫判斷；要有測試。
3. 停用後顯示內建預設列（沒有設定命令時的現行行為）。
4. `fileSuggestion`、子代理狀態列、`apiKeyHelper` 等其他命令來源：`crates/` 查無實作，不在本單。

## 與 D-414 的關係

D-414（未合入，`D-414-swe-20262788`）不改 `hook_policy.rs` 與狀態列，無同檔重疊。合入後 managed 由快照讀取，非布林 `allowManagedHooksOnly` 改寫為 true、`disableAllHooks` 忽略。一律走既有載入流程，不用 `std::fs` 直接讀 managed。

## 行數（皆不在 module-baseline）

`hook_policy.rs` 241、`hook_policy/tests.rs` 152、`statusline.rs` 186、`layer_merge.rs` 521。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/d416_status_line_policy.rs`（依字母序登記），PTY 互動，寫法參考 `d174_safe_mode_policy.rs`（約 498 行）。每組只改一個條件：

- managed `disableAllHooks`：使用者與 managed 的標記檔都不存在；拿掉該鍵則執行。
- managed `allowManagedHooksOnly`、使用者／local／`--settings` 的 `disableAllHooks`：使用者的不執行、managed 的執行；managed 未設時無警告。
- 專案 `disableAllHooks: false` 不能解除使用者的 true。
- 會話中改使用者 `statusLine.command`：受限時新命令仍不執行。
- `--bare`：使用者狀態列仍執行。

既有測試：讀碼搜尋未發現前提失效者（`d174` 的 safe mode 狀態列測試仍成立）。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-416:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d416_`（項數大於 0），另跑 `d174_`、`sa096_`。隔離 HOME、127.0.0.1 stub、假金鑰；不寫真實 `/etc`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/oh-my-moda/docs/usage.md`：「使用者層與專案層皆生效」一句（約 3036 行）與其後表格（約 3527～3531 行）補狀態列（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/oh-my-moda/docs/notes/swe/D-416.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1175 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1175-review.md`。以下為先前紀錄。

### Lead（2027-01-01）：可派

裁決表同意，`--bare` 照常執行狀態列。優先於其他 Medium 功能單。

### Lead 更正（2027-01-01）：文件路徑

使用說明正本是 `<wt>/docs/usage.md`，筆記放 `<wt>/docs/notes/swe/`，都在 worktree 根目錄的 `docs/`。上文若寫 `<wt>/oh-my-moda/docs/usage.md` 或 `<wt>/oh-my-moda/docs/notes/`，以本節為準。

### Lead 派工（2027-01-01）

**執行者：swe-20262796**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796`（分支 `D-416-swe-20262796`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。

### swe-20262796（2027-01-01）：`00299743b` 請審（測試結果尚未出來）

- `96e856d27` 測試，`00299743b` 修正與文件。
- `hook_policy.rs` `apply`：狀態列另以 `evaluate(&switches, &others, false)` 求範圍，清掉不在範圍內那一層的 `statusline`，`--bare` 不受影響。重讀走同一 `Settings::load()`。
- `d416_` 6 項：managed `disableAllHooks`；`allowManagedHooksOnly`；使用者／local／`--settings` 的 `disableAllHooks`（managed 有、無狀態列各一）；專案 `false` 不解除；會話中改命令；`--bare`。
- check（config、cli `--tests`）與 module_lint 通過。
- **尚無結果：** 修正前 `d416_`（暫時 worktree，排隊中）、修正後 `d416_`／`d174_`／`sa096_`（GitHub API 限流，稍後跑）。出來後補在本節之後。

### Lead 審查 `96e856d27`、`00299743b`（2027-01-01）：通過

- 範圍另以 `evaluate(…, false)` 計算，`--bare` 不受影響；每個限制都有解除後會執行的對照。
- 修正前的失敗結果出來後補記。修正後的測試不必另外排，放行腳本會跑：`bash /tmp/lead-pr3/restart.sh d416`，以 Bash 背景執行。

### swe-20262796（2027-01-01）：D-416 修正前結果

- Commit：`96e856d27`（測試）、`00299743b`（修正），lead 已審過。
- 修正前實跑：`d416_` 1 passed、5 failed（run 53019742474）。
- 修正後由 `restart.sh d416` 執行，結果未出。

### lead 稽核（2027-01-01）

未結。PR #1175 已開但有衝突；d416 放行腳本無輸出。下一步（lead）：併 main 後重跑。
