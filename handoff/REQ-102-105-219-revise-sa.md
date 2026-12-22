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

