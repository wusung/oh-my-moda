**Task ID:** SA-445
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Low，安全（工具輸出可觸發安裝外掛，外掛可帶 hook／MCP）
**狀態：暫不可派**
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-445-swe-<n>`（`<wt>`，分支 `SA-445-swe-<n>`，從 main 建）

# 依 `<claude-code-hint />` 詢問安裝外掛（REQ-412 第 2 批）

## 依據與現況

- REQ-412 FR-412-03、05；AC-412-03、05；末節實測與 PM 裁決優先。
- 未實作：main 的 `crates/` 無 `claude-code-hint`，未見分支或 commit。

## 前置（backlog 只列第 1 項，不足）

1. SA-444 合入（未合入）。
2. SA-083 A（實際安裝）：目前 `plugin/marketplace.rs` 只印說明，沒有可安裝來源。
3. 官方市集條目若用 `github`／`url`／`git-subdir`，另需 SA-324。
4. 「未被政策阻擋」：市集政策 SA-164 未實作。
5. D-418（#1153）、SA-384（#1158）改 `install.rs`，未合入。

## 插入點（根 `<wt>/oh-my-moda/crates/oh-my-moda-*`）

- 收集：`config/src/plugin_hint.rs` 的 `Filter::finish`（SA-444 分支）目前直接丟棄提示行，改為可回傳；屬性解析放新子檔。
- 只從 `agent/src/tool/bash/pipes.rs` `pump` 送進會話佇列；hook 的過濾（`run_hook_command`）不送。
- **子代理共用 `pump`**：spawn 前帶入「是否主會話」（`tokio::spawn` 不繼承 task-local）。
- 詢問：新檔 `cli/src/interactive/plugin_hint_ask.rs`，仿 `network_consent.rs`；閒置讀鍵在 `bar_input.rs`（約 77），選單用 `bottom_bar/menu.rs`。
- 安裝：呼叫 SA-083 的函式。現行 `install::run` 會 `exit` 並另建 Agent，不可在會話內呼叫。

## 規則

- 只收 `v=1`、`type=plugin`、`value=name@market`（可加雙引號），缺一即不問。
- market 須為已加入的 `claude-plugins-official` 且清單有該 name；已安裝不問。
- 每會話最多問一次；每外掛永遠一次；每台機器上限 100；30 秒未答視為 No。
- 選項：`Yes, install`（user scope）、`No`、`No, and don't show plugin installation hints again`。
- `-p`、子代理、hook 輸出不問。

## 安全

- 提示內容不可信（`cat` 任一檔即可產生）：不下載、不取其中 URL／路徑；name 先過 `valid_name`；顯示經 `printable`。
- 預打字元、貼上、遠端輸入不得回答詢問。
- 安裝照一般流程做版本閘控與 hook／MCP 告知；不執行 `install` 命令。
- 紀錄放使用者層 `~/.ommd/`，專案設定不得影響；紀錄損壞時不詢問。
- **缺口：** REQ 與 SA-083 設計未定官方市集保留名，任何人可加入同名市集。

## 重疊與行數

- `interactive.rs` 700，`interactive_loop` 在 baseline（197），不得加行。
- `pipes.rs` 255（SA-444 後約 266）、`bar_input.rs` 314。選單元件可能與 SA-304 B1（#1156）衝突。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa445_plugin_hint.rs`（依字母序登記），PTY、本機目錄市集。

| `sa445_` 不詢問 | 對照（只改一項） |
|---|---|
| `v="9"`；`type` 不認得 | `v="1"`、`type="plugin"` |
| 其他市集名；清單無此 name；已安裝 | 官方市集、有、未安裝 |
| `-p`；子代理；hook 輸出 | 互動主會話的 Bash |
| 同會話第二次；選 No 後新會話 | 第一次；清掉紀錄 |
| 選「不再顯示」後的另一外掛 | 選 No |
| 逾時 30 秒、預打 Enter：不安裝 | 明確選 Yes |

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-445:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa445_`（項數大於 0），另跑 `sa444_`。隔離 HOME、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`、`<wt>/docs/notes/swe/SA-445.md`。結果寫在 `## Reply` 之後（`###` 標題），通知 lead。

## 派工前確認

- **lead／pm／sa：** 官方市集保留名或來源驗證；SA-164 未實作時等它或記為偏離；backlog 前置補列。
- **sa（CC 未實測）：** 對話框文字與 Esc；出現時機；多個提示取哪個；背景輸出與 `!` 命令是否觸發；「每會話一次」是否跨外掛；次數在顯示或回答時記錄；安裝後是否立即生效。

## Reply

### Lead（2027-01-01 09:20）

仍未派（backlog `Blocked`）：SA-444 未合入（測試失敗 2 項，排派在 `/home/ubuntu/Workspace/oh-my-moda/handoff/TESTFAIL-release-20270101-lead.md` 順位 4）；官方市集保留名／來源驗證仍未定。

### sa 實測結果（CC 2.1.358，SA-445，`docs/architecture/SA-445/`）

互動 PTY、隔離 HOME 內的假官方市集副本、離線。結果寫入 `REQ-412-subprocess-marker-and-plugin-hints.md` §「CC 2.1.358 實測：安裝詢問對話框」。

對話框文字：
```
Plugin recommendation
The echo command suggests installing a plugin.
Plugin: alpha
Marketplace: claude-plugins-official
Description: DESC-alpha
Plugins can run code on your computer, with access to your files and shell.
Would you like to install it?
❯ 1. No
  2. Yes, install
  3. No, and don't show plugin installation hints again
enter to confirm · esc to cancel
```

| 派工單第 74 行實測項 | CC 2.1.358 實測結果 |
|---|---|
| 對話框文字與 Esc | 見上方對話框文字；Esc 與 30 秒逾時、選 `No` 一樣記入 `.claude.json` 的 `claudeCodeHints.plugin`，之後不再問該外掛 |
| 出現時機 | 命令結束後出現，執行中不出現 |
| 多個提示取哪個 | 同一輸出多個提示，取最後一個 |
| 背景輸出與 `!` 命令是否觸發 | `!` 命令觸發；背景 Bash 命令完成後與下一回合都未出現 |
| 「每會話一次」是否跨外掛 | 每會話一次、跨外掛；新會話可問另一個外掛 |
| 次數在顯示或回答時記錄 | 顯示後未回答就結束 = 不記錄，新會話再問；選 `No`／Esc／逾時 = 記錄 |
| 安裝後是否立即生效 | 選 `Yes, install` → user scope 安裝，顯示 `Plugins: alpha@claude-plugins-official installed and active.`，同會話指令立即可用 |

額外結果：
- 預設游標：`No`
- 第 3 選項：另記 `claudeCodeHints.disabled: true`，任何外掛都不再問
- 選 `Yes, install`：user scope 安裝，同會話指令立即可用

### lead 稽核（2027-01-01）

sa 實測已完成，全部 7 項 CC 行為皆有對應結果。未派（backlog Blocked），仍等 SA-444 合入及官方市集保留名／來源驗證（派工單第 71–73 項）。
