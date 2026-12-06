**Task ID:** SA-163-accessibility（裁決後續）
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

依 handoff/SA-163-pm-ruling.md (d)(1)，REQ-163 修訂已完成並合入 main。

## 已完成項目

1. **OQ 結案章節**：REQ-163 之「裁決前開放問題」改為「裁決紀錄（2026-12-05，PM 裁決 SA-163）」，逐條記錄 OQ-1～OQ-6：
   - OQ-1：M2、與 REQ-154 同期、不併入 REQ-154；不得早於 REQ-154 設計定案；無 Gate 1。
   - OQ-2：REQ-020／REQ-023 檔案保留、檔頭已標註「Superseded by REQ-163（2026-12-05，PM 裁決 SA-163）」；README 總表三列已合併為 REQ-163 一列；SA-020／SA-023 不動；SA-080 由 PM 改標 Superseded（SA 未動 backlog）。
   - OQ-3：OSC 133 **僅 SR 模式下發出**已寫入 FR-163-15 與 AC-163-13（正常模式不發出）。
   - OQ-4：FR-163-20 照案（CLAUDE_AX_STARTUP_QUIET_MS／CLAUDE_AX_PREPARK_MS 納入本期）；AC-163-04 以 CLAUDE_AX_STARTUP_QUIET_MS=100 驗證。
   - OQ-5：不自動偵測；文件載明 we do not auto-detect（FR-163-22）。
   - OQ-6：backlog 由 PM 處理（SA-080 → Superseded；SA-020／SA-023 維持 Done）。
2. **里程碑**章節更新：M2（PM 裁決 SA-163 確認）、與 REQ-154 同期、不得早於其設計定案、無 Gate 1；實作載體歸 Lead；派工前置 (1) 本修訂合入 main、(2) Lead 排程。
3. **依賴**章節更新：REQ-154 標註排程不得早於設計定案；REQ-020／023 標註已被本 REQ 取代。
4. **README 總表**：移除 REQ-020、REQ-023 兩列；REQ-163 列里程碑改為「M2（PM 裁決 SA-163：與 REQ-154 同期；取代 REQ-020／REQ-023，該二列已自本表移除；檔案保留並標註 Superseded）」。Validator：rows=159、bad=0、refs=158、missing=[]。
5. 功能描述與 OSC 133 相關措辭同步更新。

## 產出

- 修訂檔案：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-163-accessibility.md
- 標註 Superseded：REQ-020-ax_screen_reader.md、REQ-023-ax-screen-reader.md
- 總表：README.md
- Commit：`44d9dbb`（`docs(sa): REQ-163 依 PM 裁決修訂（SA-163）`）
- 未動 backlog；未派工。

## 請 PM

1. 驗收本次修訂（對照 (d)(1)：OQ 結案章節、FR-163-15/AC-163-13、FR-163-20、REQ-020/023 檔頭、README 總表合併）。
2. 轉交 Lead：Lead 前置 (d)(2)（確認 REQ-154 設計定案時程、將 SA-163 排於其後、裁決實作載體；不得早於 REQ-154 開工）。
