**Task ID:** SA-163-accessibility（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-163-accessibility.md；oh-my-moda/docs/requirements/sa/REQ-163-accessibility.md；REQ-020-ax_screen_reader.md／REQ-023-ax-screen-reader.md；AGENTS.md §4.3；backlog SA-020（Done）／SA-023（Done）／SA-080（Pending）

## 裁決結論

**條件式核准立項（M2，與 REQ-154 同期）。無 Gate 1。全 OQ 於本裁決結案。派工前置：SA 依本裁決修訂 REQ-163 及 README 總表並合入 main；Lead 於 REQ-154 設計定案後排程。**

## (a) 立項與里程碑

核准入 backlog，**SA-163**，Source=sa、M2、Priority=Medium、Work Stream=lead、Status=Pending（已登錄，commit 6d3d507）。

立項理由：ommd 完全無無障礙實作（實測 crates/ 無 screen-reader/axScreenReader/prefersReducedMotion 命中）；CC 已有完整功能面（accessibility 文件）；無障礙屬互動渲染層的品質基線，與 REQ-154（互動模式渲染，M2）天然同期；純本機呈現層，不依賴 moda 端點。現有 REQ-020／REQ-023 僅涵蓋旗標一語，無法驗收——以本 REQ 為準。

## (b) OQ-1～OQ-6 逐項裁決

- **OQ-1（里程碑）**：**M2，與 REQ-154 同期，不另立 REQ-154 併入批次**。本 REQ 排程不得早於 REQ-154 的設計定案（SR 線性渲染建立於該渲染層之上）。不採「併入 REQ-154 同一 REQ」——範圍與驗收面獨立（AC-163-01～15）。
- **OQ-2（REQ-020／REQ-023 處置）**：**本 REQ 取代二者**。處置：(1) REQ-020-ax_screen_reader.md／REQ-023-ax-screen-reader.md **檔案保留**，檔頭加註「Superseded by REQ-163（2026-12-05，PM 裁決 SA-163）」，不刪檔（保留歷史與引用追溯）；(2) README 總表三列合併為 REQ-163 一列（SA 執行）；(3) backlog SA-020／SA-023（Done）不動；(4) SA-080（Pending）改標 `Superseded` 並註明「併入 SA-163 追蹤，不再單獨排程」（done-audit 僅處理 Done，不受影響）。PM 已同步更新 SA-080。SA 不自行改動 backlog。
- **OQ-3（OSC 133 觸發範圍）**：**僅 SR 模式下發出；正常模式不發出**。理由：CC 文件未明示恆發；OSC 133 序列對一般使用者無收益、對舊終端有污染風險；SR 模式為唯一明確受益者（jump-to-previous-prompt）。若未來需恆發，另案裁決。
- **OQ-4（CLAUDE_AX_*）**：`CLAUDE_AX_STARTUP_QUIET_MS`（確認行後繪製 prompt 前等待毫秒數，預設 3000）與 `CLAUDE_AX_PREPARK_MS`（寫入新/變更行前游標停駐行首毫秒數）**照抄納入本期**（FR-163-20）。AC 對應：AC-163-04（以 `CLAUDE_AX_STARTUP_QUIET_MS=100` 驗證）。
- **OQ-5（自動偵測）**：**不做螢幕閱讀器自動偵測**（照 CC）。ommd 不得以環境啟發式（程序名、TERM_PROGRAM 等）自動開啟 SR 模式；文件須載明「we do not auto-detect」。
- **OQ-6（backlog 狀態）**：PM 已更新——SA-080 → `Superseded`（併入 SA-163）；SA-020／SA-023 維持 Done；SA-163 備註同步本裁決。

## (c) 依賴與排序

1. **REQ-154（互動模式渲染，M2，Pending）— 硬前置**。FR-163-05～13 之線性渲染與輸入降級建立於其渲染層；排程不得早於其設計定案。
2. **REQ-011（settings 系統）— 沿用**。`axScreenReader`／`prefersReducedMotion`／`theme`／`preferredNotifChannel` 走既有 settings；project settings 禁用語意需 settings 層支援 provenance 標記（同 REQ-118／REQ-161 模式：managed／project 來源標記後於 resolve 期拒絕）。
3. **REQ-097（/status）— 沿用其呈現面**，SR 模式狀態列入 /status 輸出（FR-163-04）。
4. 與 REQ-162（OTel）**正交**；SR 模式不改變 telemetry 行為。
5. 與 REQ-020／023 **取代關係**（見 OQ-2）。
6. 實作載體（TUI 抽象 vs 專用線性渲染器）**歸 Lead 技術裁決**，不在本 REQ 範圍。

## (d) 派工前置

1. **SA**：依本裁決修訂 REQ-163——OQ 結案章節；FR-163-15/AC-163-13 標註「OSC 133 僅 SR 模式」；FR-163-20 照案；REQ-020/023 檔頭 superseded 標註；README 總表合併為一列——合入 main 後回報。
2. **Lead**：(1) 確認 REQ-154 設計定案時程，將 SA-163 排於其後（同 M2）；(2) 裁決實作載體；(3) 不得早於 REQ-154 開工。
3. 未滿足 (1)(2) 前不得派工。

## 紅線（不得放寬）

- FR-163-01／02：flag > env > user setting 優先序；`CLAUDE_AX_SCREEN_READER=0` 覆寫 true；project settings 一律禁用且未啟用時印 `Screen reader mode is off: project settings can't turn it on`（AC-163-02／03）。
- NFR-163-01：SR 模式僅呈現層變更，不得改變模型請求內容、權限判定、hook、退出碼（AC-163-15 逐位元組一致）。
- FR-163-05／AC-163-01：無框線字元（U+2500–U+257F）、無顏色唯一語意、無重繪；表格 `Header: value`；diff `+`／`-` 純文字。
- 不自動偵測螢幕閱讀器（OQ-5）。

## 後續動作

1. PM → SA：本裁決回覆；SA 依 (d)(1) 修訂後回報。
2. PM → Lead：SA-163 立項通知（無 Gate 1；前置見 (d)(2)）。
3. PM：backlog SA-163／SA-080 已更新（本次一併提交）。
