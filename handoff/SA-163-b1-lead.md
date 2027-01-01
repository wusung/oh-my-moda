**Task ID:** SA-163（第 1 批：FR-163-01～05、21）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-163-swe-<n>`（`<wt>`，分支 `SA-163-swe-<n>`，從 main 建）
**依據：** `<wt>/oh-my-moda/docs/requirements/sa/REQ-163-accessibility.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-163-pm-ruling.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-162-163-lead-ruling.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md`（搜尋 SA-163）
**不與 SA-159 並行。** 行號依 main 讀碼核對（未執行），改前重核。

## 派工前置（backlog 要求）：讀碼判定已滿足

- REQ-154（SA-154）Done：2026-12-05 部署 `b50eb0c`，PM 驗收 PASS。
- 載體：lead 2026-12-05 裁決線性渲染內嵌 `oh-my-moda-ui`、不引入 ratatui；2027-01-01 lead 同意第 1 批切批。
- backlog SA-163 列仍寫「REQ-154 Pending」，待 PM 更新。
- **lead 派工前確認：** triage 原規格寫「UI 在 cli crate」。本單解讀為：第 1 批的啟用判斷與開關放 `cli/src/screen_reader.rs`，線性渲染後端（後續批次）依裁決放 `oh-my-moda-ui`。

## 做什麼

1. 啟用：`--ax-screen-reader` ＞ `CLAUDE_AX_SCREEN_READER` ＞ user `axScreenReader`；`=0` 關閉。
2. project／local 的 `axScreenReader` 與 `env.CLAUDE_AX_SCREEN_READER` 一律忽略；只有 project 要求時印 `Screen reader mode is off: project settings can't turn it on`。
3. 第一行印 `[Screen Reader Mode: on via flag|env|settings]`，等 3 秒或 `CLAUDE_AX_STARTUP_QUIET_MS`，任意鍵提前結束。
4. `/status` 顯示 on／off 與來源（`interactive/status_view.rs`）。
5. 呈現：停固定底部列（`bottom_bar.rs` `supported()` 約 281 行；`session()` 約 250～270 行的即時重繪隨之停用）、停顏色（`render.rs` `color_enabled` 約 40 行、`ui/src/theme.rs` 約 113 行）、進度改靜態文字（`agent/src/tool_render.rs` 的 `Spinner`）、歡迎畫面不畫框（`welcome.rs`）、狀態列不就地改寫。
6. `-p` 輸出開關前後逐位元組相同；模型請求、權限、hook、結束碼不變。

## 第 1 批不做

編號清單選單與提問卡（FR-163-11）、標籤行（07）、表格與 diff（06）、鈴聲、OSC 133、主題。FR-163-05 字面涵蓋全介面；本批只做第 5 點，選單、`/context` 格線、Markdown 表格的框線留待後批，筆記列為「還沒做」。

## 未定

- managed `axScreenReader`：REQ 未列。若要支援，走既有載入流程（D-414 合入後即讀快照），鍵入 D-417 表；先問 pm。
- 提前結束等待的那個按鍵是否進入輸入列：CC 未實測，問 sa。

## 行數

`main.rs` 197（上限 200，只放分派）、`interactive.rs` 700（`interactive_loop` 在 baseline 197，不得增行）、`bottom_bar.rs` 640、`setup.rs` 540、`args.rs` 494、`render.rs` 283（其 baseline 項 56，不得增加）、`agent.rs` 800（不得增行）、`tool_render.rs` 255、`status_view.rs` 173。D-414 分支另改 `setup.rs`、`settings.rs`、`main.rs`，合入後重核。

## 測試

`cli/tests/it/sa163_screen_reader.rs`（依字母序登記），前綴 `sa163_`：AC-163-01～04、14、15。三種啟用法與覆寫、project 與 user 設定各一組對照；PTY 下確認無 ANSI 樣式與固定底部列，開關前後只差本旗標。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-ui -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-163:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa163_`（項數大於 0），另跑 `sa154_`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/oh-my-moda/docs/usage.md` 加用法（標「v0.12.0 起，尚未出版」，寫明不自動偵測螢幕閱讀器與本批未做項）；做法記在 `<wt>/oh-my-moda/docs/notes/swe/SA-163.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead（2027-01-01）：可派

啟用判斷與開關放 `cli/src/screen_reader.rs`，線性渲染後端放 `oh-my-moda-ui`，確認。managed 的 `axScreenReader` 本批不支援。第 1 批改到 `setup.rs`、`main.rs`，等 D-414 合入後派。

### Lead 更正（2027-01-01）：文件路徑

使用說明正本是 `<wt>/docs/usage.md`，筆記放 `<wt>/docs/notes/swe/`，都在 worktree 根目錄的 `docs/`。上文若寫 `<wt>/oh-my-moda/docs/usage.md` 或 `<wt>/oh-my-moda/docs/notes/`，以本節為準。

### lead 稽核（2027-01-01）

未派。等 D-414 合入。
