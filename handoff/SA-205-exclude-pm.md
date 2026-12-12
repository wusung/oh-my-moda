**Task ID:** SA-205-exclude-pm
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** SA-205（Device Code Flow，REQ-101）PR #36 退回達輪數上限（5 次，實作缺陷＋衝突），已達「排除或修到好」裁決門檻。SA-205-exclude-lead.md 已裁決：SA-205 已排除出 v0.2.0 範圍，PR #36 作廢。backlog SA-205 列目前為 Redo，需 PM 以 release-plan.sh 正式排除（出版計畫只由 PM 改，hook 強制）。
**Scope:** 以 scripts/release-plan.sh 將 SA-205 從 v0.2.0 排除（延到下一版），並回覆 PLAN OK 與 release.sh --lines 輸出；PR #36 仍 OPEN，建議使用者在 GitHub 關閉（lead 不直接執行 gh）。
**Acceptance Criteria:** backlog SA-205 列狀態確認為排除/Redo；release-plan.sh 執行輸出貼於本單 Reply。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-exclude-pm.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-exclude-lead.md（lead 已裁決，SA-205 排除 v0.2.0，PR #36 作廢）
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-205-verify-fail.md（5 次退回紀錄，分類實作缺陷＋需求待釐清）
3. Bash：在主 tree 執行 scripts/release-plan.sh 將 SA-205 排除出 v0.2.0，貼真實輸出
4. 本單 Reply 區寫 `**lead 裁決：排除 SA-205 出 v0.2.0**`＋理由，最後一行 `**PLAN OK**`（PM 照做、不重新裁決）
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不直接執行 gh；PR #36 關閉由使用者在 GitHub 執行；排除理由：device_code_flow.rs 僅為模擬（寫死 URL／代碼、無 HTTP），5 輪退回仍未收斂，資源不應繼續投入。

## Reply

coord: 依 SA-205-exclude-lead.md 裁決（2026-12-10），SA-205 已排除 v0.2.0，PR #36 作廢。本單請 PM 以 release-plan.sh 正式執行排除並回 PLAN OK。
