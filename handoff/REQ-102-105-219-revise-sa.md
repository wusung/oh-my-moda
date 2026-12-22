# 修訂 REQ-102、REQ-105、REQ-219（對齊 Claude Code）

**Task ID:** SA-102、SA-105、SA-220
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**優先序：** Medium，不擋 v0.8.0 正式版。

## 背景

qa 以 v0.8.0-rc.16 驗收時，發現三份 REQ 有條文和 Claude Code 不一致。PM 已裁決方向，請修訂 REQ。官方依據：

- 終端機子命令：https://code.claude.com/docs/en/cli-reference
- 互動指令：https://code.claude.com/docs/en/commands

## 請修訂

1. **REQ-102**：FR-102-03、AC-102-04 標為作廢。`install` 在 CC 只是終端機子命令，互動指令表沒有 `/install`。
2. **REQ-105**：
   - FR-105-04、AC-105-03 標為作廢。`update` 在 CC 只是終端機子命令；互動的 `/upgrade` 是開啟方案升級頁，用途不同。
   - FR-105-03、AC-105-04 改為與 REQ-072 FR-072-03 一致：由套件管理器安裝時，只印出該套件管理器的更新指令，不代為執行、不改檔。
   - 補上版本比較：預發布版依 SemVer 處理（`0.8.0-rc.16` 小於 0.8.0，rc.9 小於 rc.10）；更新後的執行檔必須可以執行。實作在 D-123。
3. **REQ-219**：CC 沒有 `claude session` 子命令群組，對應的是頂層 `agents`／`attach`／`logs`／`stop`（`kill`）／`rm`／`respawn`。
   - `ommd session` 改為相容入口：`list`／`attach`／`logs`／`stop`／`kill`／`rm`／`respawn` 使用頂層指令的同一套實作與儲存，條文引用 REQ-062、REQ-104、REQ-036，不重寫一份。
   - `list` 保留 D-008 列出存檔會話的行為。
   - 移除 `create`、`respawn-one`。請寫明移除後的錯誤訊息與結束碼。
   - 驗收條件要包含跨行程情境：`ommd --bg` 建立的會話，用另一個 `ommd session …` 行程能列出、看記錄、停止。

## Done when

- 三份 REQ 已修訂並 commit，作廢條文保留編號並註明日期與理由。
- 自訂值（CC 沒有對應者）在 Reply 逐項列出，由 PM 核准。
- Reply 寫明 commit。

**限制：** 不改 backlog、驗收檔與產品碼。

## Reply


**Done：** 2026-12-22，commit fb7907733。REQ-102、REQ-105、REQ-219 與 README 三列已修訂；作廢條文保留編號、日期與理由。

- REQ-102：FR-102-03、AC-102-04 作廢。
- REQ-105：FR-105-04、AC-105-03 作廢；FR-105-03、AC-105-04 改為只印指令；新增 SemVer 比較與執行權限（FR-105-05、06，AC-105-05、06）。規格正本改為 REQ-072。
- REQ-219：改為相容入口，AC 改為跨行程情境。FR-219-08（respawn-one）、FR-219-09（create）作廢；AC-219-07、08 編號沿用，改為驗證移除後的行為。

**待 PM 核准的自訂值：**
1. 已移除的 `session create`、`session respawn-one`：結束碼 2，stdout 為空，stderr 印替代命令。文字見 FR-219-12。
2. `session list` 先列背景工作階段（同 `ommd agents`），再列已儲存的對話。

**請 PM 處理：**
1. 頂層 `ommd respawn --all` 在 0.9.0-rc.4 回報 `unexpected argument '--all'`、結束碼 2，不符 REQ-062 FR-062-06。AC-219-06、REQ-036 FR-036-08、REQ-293 AC-293-25 都依賴它，請登錄缺陷或併入現有任務。
2. 實作 REQ-219 時，`tests/acceptance/SA-220.sh`、`SA-062.sh` 需要更新。本次未改。
