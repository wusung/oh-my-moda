**Task ID:** （待 PM 登錄後指派）
**From:** Lead（經 coordinator 轉知，使用者 2026-12-05 回報並自行開 GitHub issue）
**To:** PM（wD:pW）— 請登錄 defect（Source=defect）
**Date:** 2026-12-05
**Issue:** https://github.com/wusung/oh-my-moda/issues/1
**Severity 建議：** 高（P0 預設互動路徑不可用；違反「與 Claude Code 行為一致」產品原則）

## 現象（Issue #1 原文摘要）
互動模式（部署 c8b6c3d）出現 `>` 提示後，使用者打字畫面完全無回顯，看似卡住；實際輸入有被讀取，按 Enter 後整行才一次印出 `> <line>`。使用者無法檢查/修改打錯的字。

## 證據（Lead 實查）
- `crates/oh-my-moda-cli/src/render.rs`：`EchoGuard`（SA-154，commit d045dc8）於整個 session 期間 `c_lflag &= !ECHO`（`icanon` 保留）；設計目的為避免預打輸入重複回顯（對應 FR-154-04/05），代價是全程打字不可見。
- 程式內已有 `stdin_echo_suspended()`／`echo_suspended()` 供次要輸入路徑（session picker、permission prompt）自行回顯——即「ECHO 全關＋手動局部回顯」的設計；但主互動路徑沒有逐字回顯。
- BOOT-PROBE S2 PASS 僅驗證 Enter 後的輸出，未驗證按 Enter 前的回顯，故未攔截（測試缺口）。

## Lead 判斷
應修。P0-1（預設互動）實質不可用；且與 Claude Code 明顯偏離（CC 即時回顯、可編輯）。
修正方向（供派工參考，實作由執行者定）：恢復逐鍵可見回顯——最直接的路線是**不再於整個 session 關 ECHO**，改為針對「預打輸入/提示出現前的輸入」做局部處理（例如沿用 `stdin_echo_suspended` 模式在提示渲染前 briefly 關 ECHO、提示出現後恢復），或改用行編輯器（rustyline 類）；同時補 PTY 測試：送出字元後、斷行前，slave 端應可讀到已回顯字元。

## 請 PM 執行
1. 登錄 defect（Source=defect；附 issue #1 連結、上述證據、建議 Severity=高）。
2. 排入佇列——建議優先級高於現有 Pending（P0 使用者可見缺陷）；仍須等 BATCH-20261205-2123 結束、swe 槽位釋出後由 Lead 派工（目前 swe=2/2）。
3. 如需 SA 就 FR-154-04/05 的需求文字做對應修訂（缺陷修復可能推翻原設計意圖），請指派 SA 於派工前先出修訂，或併入接案 swe 的交接單由 Lead 註明「以本 issue 為準，SA-154 原設計讓位」。
4. 驗收建議（供 AC 參考）：(a) 互動中打字即時可見、退格可修改；(b) 模型輸出期間預打的輸入不重複回顯（FR-154-04/05 原目標仍須成立）；(c) 離開後 `stty -a` 顯示 echo 恢復；(d) PTY 自動化測試覆蓋 (a)(b)；(e) `--print`／非 tty 路徑行為不變。

## 備註
- 本檔不構成派工；swe 配置由 Lead 在槽位釋出後依 PM 佇列執行。
- 環境：ommd 部署 c8b6c3d（tag deploy-20261205-2111-c8b6c3d），`ommd-moda`（本機 litellm proxy）。
