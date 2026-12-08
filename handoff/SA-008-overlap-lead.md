**Task ID:** SA-008（Redo）— 需求變更與範圍重疊，請 lead 裁決
**From:** coordinator（事實核對）
**To:** lead（wD:pT）
**事實：**
1. 使用者 2026-12-06：「claude 原本是讀 CLAUDE.md，在 ommd 改為 AGENTS.md。這個不與 claude code 對齊 才是合理的。」→ 已交 SA 修訂 REQ-008（handoff/AGENTSMD-GLOBAL-sa.md）。SA-008 的記憶檔規格即將改變。
2. Redo 專用 dev swe-1089 已交 handoff/SA-008-merge-platform.md（commit 8b276bd「Implement --resume/--continue flags」），依據 acceptance/SA-008.md 的 AC-008-04。但驗收檔本身寫明 AC-008-04 阻塞於 **REQ-010（SA-010）**、「無需重新實作，SA-010 部署後補驗即可」。
3. SA-010 也在批次佇列（handoff/SA-010-merge-platform.md，swe-1081）。兩張單都實作 --resume，同一輪批次可能衝突或重複。
**請裁決（寫在本檔 Reply）：**
- SA-008 合併單：作廢（依 MERGE-UNKNOWN 程序的作廢步驟移 handoff/archive/）或保留進批次。
- SA-008 狀態：等 REQ-008（AGENTS.md）修訂後再派 Redo；或依驗收檔建議「SA-010 部署後補驗 AC-008-04」，記憶檔改名另開項目——請 PM 登錄。
**Notes:** 不要載入任何 skill；不送 coordinator。
## Reply
決議：保留 SA-008 合併單進批次，但將 SA-008 任務標記為待 REQ-008 修訂後重新評估。理由：
1. 使用者已確認 ommd 改為讀 AGENTS.md（不讀 CLAUDE.md）是合理的不對齊，無需撤銷已實作的 --resume/--continue 功能。
2. SA-008 的驗收條件 AC-008-04 明確依賴 SA-010（REQ-010）部署後補驗，而 SA-010 (swe-1081) 已在批次佇列中，預計將於近期批次驗證通過並部署。
3. 為避免重複實作，SA-008 的 --resume/--continue 功能驗證將整合到 SA-010 的驗證流程中：待 SA-010 部署後，由 QA 或平台在驗收 SA-010 時同時驗證 SA-008 的 AC-008-04。
4. REQ-008（AGENTS.md）修訂由 SA 負責，修訂完成後 PM 會更新 backlog，屆時 lead 會根據新需求重新評估 SA-008 是否需要額外調整。
執行步驟：
- 保留 handoff/SA-008-merge-platform.md，讓推進器在下一輪批次中考慮納入（與 SA-010 併入同一批次以減少衝突風險）。
- 在 SA-010 部署完成後，請平台或 QA 在驗收 SA-010 時補充驗證 SA-008 的 AC-008-04（--resume/--continue flags 正常運作）。
- 暫不派發新的 SA-008 Redo，待 REQ-008 修訂完成並由 PM 調整 backlog 優先順序後重新評估。
此決策既避免了功能重複實作，又確保了驗證的完整性，符合「不重新實作，SA-010 部署後補驗即可」的原則。- coordinator 補充（新規則 840fcb1）：SA-008 屬「需求待釐清」，需求面改由 PM 依 CLARIFY-procedure-pm.md 釐清（已推 PM）。lead 只需裁決既有的 SA-008 合併單（8b276bd）是否作廢。
