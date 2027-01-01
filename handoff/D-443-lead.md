**Task ID:** D-443
**From:** lead（triage 擬稿）　**To:** swe-20262788
**執行者：swe-20262788**
**優先度：** High（PM 2027-01-01）
**前置：無。** 分兩個 commit，見末節定案；第 1 個不等 SA-441
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-443-swe-20262788`（`<wt>`，分支 `D-443-swe-20262788`，已從 main 建好；現在只做末節的 PR 1）

# 權限詢問游標在 `No` 時按 `Shift+Tab`

依據：REQ-407 FR-407-16（CC 2.1.358；`<wt>/oh-my-moda/docs/architecture/SA-441/cc-2.1.358-dialogs-redirect.txt`）：`Bash` 詢問游標在 `No` 時，`Shift+Tab` 與 `Tab` 相同；打字後 Enter → 命令不執行、文字送給模型。主對話與背景子代理相同。

## 根因（`crates/oh-my-moda-{ui,agent}/src/`，讀碼）

- main：`stdin_gate/menu.rs` 的 `Press::BackTab` 只看 `menu.back_tab`，**不看游標**；`approval_prompt/dialog.rs` 只有 accept edits 項會設值。
  - `Bash` 詢問：`No` 上無作用（backlog 所述）。
  - **編輯詢問：游標在 `No` 按 `Shift+Tab` 會核准寫檔並切 accept edits。**
- SA-441（`5f15a8eb7`，未合入）：加 `amend_on_back_tab = Some(0)`，`No` 仍無作用，編輯詢問行為不變。

## 做法

1. `Menu::amend_on_back_tab` 改 `Vec<usize>`；另加 `deny_item: Option<usize>`（游標在此項時，`Shift+Tab` 絕不選定任何項目）。
2. `Dialog::new`：`deny_item` 一律設為最後一項（`No`）；`bash` 清單 `[0, No]`，其他工具為空。
3. `Press::BackTab` 依序：`back_tab` 有值且游標不是 `deny_item` → 選它；否則游標在清單內 → 比照 `Tab` 開始輸入；否則無作用。

| 詢問種類 | 游標 `Yes` | 中間項 | `No` |
|---|---|---|---|
| `bash`（含背景、unsandboxed） | 附加說明 | 無作用 | 附加說明（本單） |
| write／edit（有 accept edits） | 切 accept edits | 切 accept edits | **無作用**（本單） |
| cwd 外 read、webfetch、MCP、其他 | 見末節定案 | 見末節定案 | 見末節定案 |

- 除「切 accept edits」外，`Shift+Tab` 不改權限模式。
- `Shift+Tab` 後空白按 Enter：沿用 `Tab` 現行行為（等同 `No`、中斷回合）。
- 輸入中再按 `Shift+Tab`：不得選定任何項目。選項標籤維持 `No › `。

## 重疊與行數

- SA-396（In Progress）也改 `menu.rs`、`menu/tests.rs`：沿用 `start_editing`，後合入者解衝突。
- `menu.rs` 316、`dialog.rs` 182，皆不在 module-baseline；不得調高基準。

## 測試（先寫，確認修正前失敗；前綴 `d443_`；`menu/tests.rs`、`dialog/tests.rs`）

- `No` 按 `Shift+Tab`、打字、Enter → 選 `No` 且帶文字。
- 同選單清單不含 `No` → 無作用（對照上條）。
- `back_tab` 有值、游標在 `deny_item` → 無選定結果；對照只改游標為 `Yes` → 選 accept edits。
- 輸入中按 `Shift+Tab` → 無選定結果；之後 Enter 仍選 `No`。
- `Dialog`：`bash` 清單 `[0, No]`，對照只改工具名 → 空；write 的 `deny_item` 為 `No`。

過期測試：`sa441_only_bash_amends_on_back_tab` 期望值改為 `[0, No]`／空；`sa441_back_tab_*` 只改欄位型別，斷言不放寬。`back_tab_selects_its_item_only_when_present` 不變。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-ui -p oh-my-moda-agent --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-443:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <前綴>` 對 `oh-my-moda-ui`、`oh-my-moda-agent` 各跑 `d443_`、`sa441_`（項數大於 0）。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- `<wt>/docs/usage.md`「附加說明」段（約 6665 行）：`Bash` 詢問的 `Yes`、`No` 皆可用 `Shift+Tab`；編輯詢問在 `No` 上無作用（標「v0.12.0 起，尚未出版」）。做法記在 `<wt>/docs/notes/swe/D-443.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

1. **lead：** 編輯詢問 `No` 上暫定「無作用」（寧可不核准）。FR-407-16、REQ-316 寫 `Shift+Tab` 直接切 accept edits，未區分游標；SA-441 的編輯對照只測游標在第 1 項。
2. **pm：** backlog D-443 只寫「無作用」，未涵蓋編輯詢問會核准寫檔；是否提高優先度。標籤差異（CC 為 `No, and tell Claude what to do differently`）是否另立單。
3. **sa：** 編輯詢問游標在 `No`、中間項按 `Shift+Tab`；read、webfetch、MCP 詢問；`No` 上按後空白 Enter。CC 若在 `No` 上是別的行為再修訂。

## Reply

### Lead（2027-01-01）：編輯詢問先實測再定案

選項本身標示了 `shift+tab` 是「接受並切 accept edits」的快捷鍵，按下時不看游標，有可能就是 CC 的行為。因此不先認定是缺陷：請 sa 實測編輯詢問游標在 `No` 與中間項時按 `Shift+Tab`，有結果後才決定 `deny_item`。`Bash` 詢問的部分照本單。

### PM 定案（2027-01-01，REQ-407 末節 `c9ba646d5`）：以此為準

| 詢問種類 | 游標在 `No` 時按 `Shift+Tab` |
|---|---|
| Write、Edit | **不得核准、不得切模式**，無作用（比 CC 嚴） |
| cwd 外 Read | **不得核准**，無作用（比 CC 嚴） |
| Bash、MCP | 開啟附加說明，與 `Tab` 相同。空白 Enter＝拒絕且不送請求；打字後 Enter＝拒絕並帶文字 |
| WebFetch | 無作用 |

游標在其他位置照現行行為，本單不改；與 CC 仍不同的部分由 triage 另列。

**分兩張 PR（lead）：**
1. **PR 1（High，現在就做，從 main 建）：** 只加 `deny_item`，游標在 `No` 時 `Shift+Tab` 絕不選定任何核准項目，適用所有詢問種類，包括之後新增的。測試：Write、Edit、cwd 外 Read 在 `No` 上按 `Shift+Tab` → 沒有選定結果、模式不變、檔案沒有寫入；對照：游標在 `Yes` → 切 accept edits。另以互動畫面測一次 Write，以檔案是否存在判定。
2. **PR 2（SA-441 合入後）：** Bash、MCP 在 `No` 上開啟附加說明。

### Lead 審查 c1490ec5e（2027-01-01）：通過，可放行

所有詢問種類都登記拒絕項，畫面測試以檔案是否存在判定，並有游標在 `Yes` 的對照。請以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d443`。第 2 張 PR 等 SA-441 合入。

### Lead（2027-01-01）

第 1 張 PR #1186 已開，review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1186-review.md`），等合併。第 2 張 PR 等 SA-441（#1178）合入後派。

### Lead（2027-01-01 08:50）

SA-441 已合入（`e2b6c5f474b5`），第 2 張 PR 可派，排在 D-447、D-448 與做到一半的分支之後。
