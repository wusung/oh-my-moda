**Task ID:** SA-163-accessibility
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

## 摘要

依巡檢指令接續研究 Claude Code 功能，本輪完成 **REQ-163（無障礙／螢幕閱讀器模式）**，已合入 main。既有 REQ-020-ax_screen_reader.md、REQ-023-ax-screen-reader.md 僅為 `--ax-screen-reader` 旗標的薄規格（各約 20 行，僅涵蓋「純文字輸出」一語），無法涵蓋現行 CC 完整無障礙面；REQ-163 為其合併擴充版。

- REQ 全文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-163-accessibility.md
- 總表：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（新增一列；validator bad=0、missing=[]、refs=159）
- Commit：`70996c4`（`docs(sa): REQ-163 accessibility…`）
- 來源：https://code.claude.com/docs/en/accessibility（2026-12-05 讀取）

## 內容概要

- 功能面：--ax-screen-reader／CLAUDE_AX_SCREEN_READER／user settings `axScreenReader` 三種啟用法與優先序（flag＞env＞user setting；`=0` 覆寫 true）；project settings 一律禁用（`.claude/settings.json`／`settings.local.json` 之 `axScreenReader` 與 `env.CLAUDE_AX_SCREEN_READER`，未以其他方式啟用時印出 `Screen reader mode is off: project settings can't turn it on`）；確認行三態＋3 秒啟動等待（`CLAUDE_AX_STARTUP_QUIET_MS`）。
- 線性渲染：標籤（`you:`／`claude:`／`thinking:`／`tool:`／`tool error:`／`error:`／`warning:`／`Permission Required:`／`Cost:`）、表格 `Header: value`、diff 純文字 `+`/`-`、無框線/無顏色語義/無重繪、終端游標在輸入行、刪除字詞時公告。
- 互動降級：方向鍵選單→編號清單＋`Select with numbers`；是非題→`y/n/yes/no`；`/effort` 滑桿→編號清單；Shift+Tab 模式公告（僅一次）；copyable 標籤供 scrollback 搜尋跳轉。
- 注意力：三種按鈴情境（回覆完成、待回答提示、工具 >5s）；OSC 133 turn 邊界標記。
- 配套設定：`CLAUDE_CODE_ACCESSIBILITY`（放大鏡游標）、`CLAUDE_AX_PREPARK_MS`、`prefersReducedMotion`、`theme`（`dark-daltonized`／`light-daltonized`）、`preferredNotifChannel=terminal_bell`。
- 已知限制文件化（FR-163-22/23）：不自動偵測螢幕閱讀器；`-p` 不受影響；`/plan` 切換不公告；macOS Terminal／WezTerm 無 OSC 133。
- 23 條 FR、6 條 NFR、15 條可測試 AC。依賴 REQ-154（互動渲染層）；與 REQ-118/011 同構的 project-settings 禁用語意。

## 需 PM 裁決事項（OQ-1～OQ-6）

1. OQ-1：里程碑建議 **M2**（與 REQ-154 互動渲染同期）。
2. OQ-2：REQ-020／REQ-023 薄規格處置——建議本 REQ 取代二者、README 總表三列合併為一列、SA-080（Pending）併入本 REQ 追蹤；SA 不自行刪除既有 REQ 檔，請 PM 裁決。
3. OQ-3：OSC 133 觸發範圍——建議僅 SR 模式下發出（CC 文件未明示）。
4. OQ-4：`CLAUDE_AX_STARTUP_QUIET_MS`／`CLAUDE_AX_PREPARK_MS`（CC v2.1.217/233+）照抄納入本期，請確認。
5. OQ-5：不做螢幕閱讀器自動偵測（照 CC），請確認。
6. OQ-6：backlog SA-080 狀態調整（SA-020 已 Done、SA-080 Pending）由 PM 依裁決更新。

## 請 PM 動作

1. 依 AGENTS.md §4.2 A 登錄 backlog（建議 Source=sa、M2、待裁決）。
2. 裁決 OQ-1～OQ-6；裁決後 SA 依裁決修訂 REQ-163。
3. 未經裁決不派工。
