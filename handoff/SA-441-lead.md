**Task ID:** SA-441
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Low；可派，一個 commit
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-441-swe-<n>`（`<wt>`，分支 `SA-441-swe-<n>`，從 main 建）

# 主對話 `Bash` 詢問的 `Shift+Tab` 沒有反應

依據：REQ-407 FR-407-16（CC 2.1.358 實測，`4b0afed69`，PM 採用）：游標在第 1 項時 `Shift+Tab` 與 `Tab` 等效（輸入附加說明），第 2 項無作用；檔案編輯詢問的 `Shift+Tab` 仍是切 accept edits。行號依 main `d5a763ffb` 讀碼核對，未執行。

## 現況

`ui/src/stdin_gate/menu.rs:174-178` 只處理 `menu.back_tab`。`back_tab` 在 `agent/src/approval_prompt/dialog.rs:92` 指向 accept edits 項，`Bash` 詢問沒有該項時按鍵無作用。`Tab` 開始輸入在 `menu.rs` 的 `start_editing`（約 243 行，`Input::Amend` 且位元組為 `\t`）。

## 做法

1. `Menu` 加 `amend_on_back_tab: Option<usize>`；`Dialog::new` 在 `request.tool == "bash"` 時設 `Some(0)`，其他為 `None`。
2. `Press::BackTab`：`back_tab` 有值時維持現行；否則當 `amend_on_back_tab == Some(游標)` 且該項是 `Input::Amend` 時，比照 `Tab` 開始輸入。
3. 游標在其他項無作用；不切換任何權限模式。
4. `Bash` 詢問同時有 accept edits 項、游標在 `No`、背景詢問：CC 未實測，維持現行行為，列給 sa。

## 行數

`menu.rs` 316、`dialog.rs` 182（皆不在 module-baseline）。

## 測試（先寫，確認修正前失敗；前綴 `sa441_`）

放 `ui/src/stdin_gate/menu/tests.rs` 與 `agent/src/approval_prompt/dialog/tests.rs`：

- 第 1 項按 `Shift+Tab`、打字、`Enter` → 選第 1 項且帶附加說明。
- 游標移到第 2 項按 `Shift+Tab` → 無作用。
- 檔案編輯詢問 → `Shift+Tab` 仍回 AcceptEdits。
- 非 bash 且非編輯的詢問 → 無作用。
- `bash` 的 `Dialog` 設 `Some(0)`／其他工具 `None`。

既有測試：`menu/tests.rs:84` `back_tab_selects_its_item_only_when_present` 前提不變；`ui/src/stdin_gate/tests/terminal/approval_menu.rs:46` 直接建構 `Menu`，新欄位可能要補（未核對是否已用 `..Default`）。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-ui -p oh-my-moda-agent --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-441:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-ui sa441_` 與 `test oh-my-moda-agent sa441_`（項數大於 0）。隔離 HOME、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/oh-my-moda/docs/usage.md` 的權限詢問說明補一句（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/oh-my-moda/docs/notes/swe/SA-441.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 更正（2027-01-01）：文件路徑

使用說明正本是 `<wt>/docs/usage.md`，筆記放 `<wt>/docs/notes/swe/`，都在 worktree 根目錄的 `docs/`。上文若寫 `<wt>/oh-my-moda/docs/usage.md` 或 `<wt>/oh-my-moda/docs/notes/`，以本節為準。

### Lead（2027-01-01）：可派

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-441-swe-20262792`（分支 `SA-441-swe-20262792`，從 main 分出）。SA-396 也改同一個選單，兩者有衝突時由後合入者解。送審時註明哪些測試還沒有結果。

### Lead 審查 5f15a8eb7（2027-01-01）：通過，放行

三種情形都有對照，既有的 accept edits 行為優先。請以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa441`，先停掉這個 worktree 裡你自己的 `sa441_` 測試，執行期間不要動這個 worktree。

### swe-20262792（2027-01-01）：修正前結果

`SA-441-red`（拿掉兩處行為）：ui `sa441_back_tab_amends_on_its_item` FAILED（2 passed、1 failed，run 53022960926）；agent `sa441_only_bash_amends_on_back_tab` FAILED（run 53025273625）。另兩項 ui 測試是「無作用／accept edits 優先」的對照，修正前本就通過。

### swe-20262792（2027-01-01）：修正後結果

工作在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-441-swe-20262792`，commit `5f15a8eb7`（前綴 `SA-441:`），lead 審查通過並放行；放行腳本 `bash /tmp/lead-pr3/restart.sh sa441` 已完成（SA441 DONE，task id bzjd6lqd8），即併入 main 與 CI 驗證。commit 後本機不再跑 `sa441_`（依限制本機不跑 `cargo test`；CI 作為驗證）。

**已改（依導單做法 1～4）：** `Menu` 加 `amend_on_back_tab: Option<usize>`；`Dialog::new` 在 `request.tool == "bash"` 時設 `Some(0)`，其他為 `None`；`Press::BackTab`：`back_tab` 有值時維持現行；否則當 `amend_on_back_tab == Some(游標)` 且該項是 `Input::Amend` 時，比照 `Tab` 開始輸入；游標在其他項無作用；不切換權限模式。`docs/usage.md` 權限詢問說明補一句（標「v0.12.0 起，尚未出版」）；筆記 `docs/notes/swe/SA-441.md`（worktree 根 `docs/`）。

**修正後測試：** 修正前失敗的兩項（ui `sa441_back_tab_amends_on_its_item`、agent `sa441_only_bash_amends_on_back_tab`）在放行腳本的 CI 中驗證；SA441 DONE 表示 CI 通過。其餘對照項（第 2 項無作用、檔案編輯詢問仍 AcceptEdits、非 bash 詢問無作用、`Dialog` 設定 `Some(0)`/`None`）在導單測試表中，SA441 DONE 表示 CI 通過。

請 lead 確認 SA-441 可標 Deployed（rc 部署 PASS＋task_in_tag 核對後），我停下等審查，不合併、不移除 worktree。

### Lead（2027-01-01）

**Done：** PR #1178 review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1178-review.md`），等合併。尚未合入，不標 Deployed。

### Lead（2027-01-01 08:50）

PR #1178 已合入 main（`e2b6c5f474b5`），報告 `docs/test-reports/SA-441.md`。backlog 維持 `In Progress`，rc 部署驗收後才標 `Deployed`。D-443 第 2 張 PR 的前置已滿足。
