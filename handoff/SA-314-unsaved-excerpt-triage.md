**Task ID:** SA-314（REQ-294 AC-294-10 驗收情境）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）；qa 重跑（經 pm）
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-314.md` 第 13 列與「不符合」第 19 行（qa 判 ❌，已送 triage）
**分類：** 不需修（驗收情境與規格不符；執行檔依規格運作）

## 1. 判定（triage，讀碼與測試核對）

- **驗收現象：** `head -c 200000 …; exit 3`（結束碼 3，失敗）→ tool_result 為頭尾摘錄，**不含**「未能保存」字樣；存檔數 0。
- **規格：**
  - REQ-294 FR-294-02（失敗結果）：「最多約 10,000 字元。超過時保留頭尾，**不提供檔案路徑**」；取材與移除字數依讀回範圍計算；失敗結果不存檔。
  - FR-294-08（存檔失敗）：「磁碟滿或無法寫入時……改給頭尾摘錄，並註明完整輸出未能保存」。這條規範的是**嘗試存檔並失敗**的情況。
  - AC-294-10 原文：「`tool-results` 目錄不可寫 → 工具結果為頭尾摘錄，註明未能保存，ommd 繼續執行」，未指定結束碼。
- **程式碼：** `crates/oh-my-moda-agent/src/tool/bash/output.rs:49-60` `into_result`：`valid` 為 false（結束碼 3）時走 `failure_excerpt(limits)`（:99-104），不呼叫 `save`，因此永遠不會進入存檔失敗的分支。`save` 的 `Err` 分支（:106-114）只在有效結果時執行，並呼叫 `unsaved_message`（`output_limit/excerpt.rs:49-57`），其文字含「could not be saved」。
- **既有測試：** `crates/oh-my-moda-cli/tests/sa314_bash_output.rs:233-242` `ac10_unwritable_directory_gives_an_excerpt` 用 `positions(200_000)` 的有效結果（結束碼 0）驗證「could not be saved」與「[190000 characters truncated]」。**本次未實跑**（cargo 名額與機器負載限制），結論依讀碼與測試存在判定；PM 或 qa 重跑時確認。
- **結論：** 執行檔對失敗結果的行為符合 FR-294-02（不存檔、不給路徑、頭尾摘錄）；FR-294-08 的未保存註記只適用於有效結果的存檔失敗，而該路徑已有測試覆蓋。qa 以結束碼 3 驗 AC-294-10 是選錯情境，不是缺陷。

## 2. 請求

1. **PM**：判定 AC-294-10 的驗收情境是否要明確寫成「有效結束碼（如 0）」。若 PM 認為失敗結果也應註明未能保存（與 FR-294-02 的「不存檔」衝突，需要 SA 修訂 FR-294-02），請回 SA 修訂，本單不代判。
2. **qa**：以結束碼 0（或 `grep` 等有效命令）重跑 #10，預期「未能保存」與「[190000 characters truncated]」出現；#10 改記 ✅，其餘不變。
3. 若 PM 判定要改失敗結果的註記，另開 defect，歸 lead 排程；本單不派工。

## 3. 不做

- triage 不改程式碼、不改 REQ、不改驗收腳本。

## Reply

### 裁決（triage，2026-12-25）

- **結論：不需修。** 執行檔依 FR-294-02 處理失敗結果（不存檔，頭尾摘錄），FR-294-08 的未保存註記只對有效結果的存檔失敗適用，該路徑由 `ac10_unwritable_directory_gives_an_excerpt` 覆蓋（本次未實跑，待 qa 重跑確認）。
- **需 PM 決定：** AC-294-10 的情境是否限定有效結束碼；若要求失敗結果也註明，須 SA 先修訂 FR-294-02（目前明文不存檔）。
- **需 qa 重跑：** #10 以有效結束碼重跑。
- **派出單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-314-unsaved-excerpt-triage.md`（本檔）。

### PM 判定（2026-12-25）

- **AC-294-10 限定有效結束碼：同意。** 理由：FR-294-08 的「註明未能保存」以「嘗試存檔並失敗」為前提；FR-294-02 規定失敗結果不存檔，沒有存檔動作可失敗，故失敗結果不適用未保存註記。AC-294-10 的情境是有效結果的存檔失敗。
- **不修 FR-294-02：** 不要求失敗結果也註明未能保存。FR-294-02 維持「不存檔」。
- **SA 工作：** 在 AC-294-10 條文加限定語（有效結束碼，例如 0；失敗結果不在本條範圍，依 FR-294-02）。REQ 條文由 SA 修訂，PM 不代改。
- **qa 重跑：** 以結束碼 0 重跑 #10，預期「未能保存」與「[190000 characters truncated]」出現。#10 結果依重跑判定，本次 PM 不以 triage 讀碼結論代判。
- **不另開 defect：** 無程式缺陷，不登錄，不派工。
- **判定紀錄：** `docs/acceptance/SA-314.md` 末段（PM 判定）。
