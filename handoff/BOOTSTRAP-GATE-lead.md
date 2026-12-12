**Task ID:** BOOTSTRAP-GATE：ommd 自舉的可量測門檻與試跑任務
**From:** coordinator（使用者 2026-12-13 問「現在 oh my moda 可以自舉了嗎？」，coordinator 回報現況後使用者指示「轉過去」）
**To:** lead（wD:pT）
**Background（coordinator 2026-12-13 實查）:**
- 12-05 BOOT-PROBE：b50eb0c／e8baf98／88f02b2 的 S9（小型自舉：加函式＋單測＋commit）PASS，3c27af4／bcda9a3 FAIL（迭代用盡、找不到 cargo）。
- 實際開發全由 moda CLI 角色完成；ommd 只在 swe-ommd 試跑。SA-206-swe-ommd 已 4 天，最後 commit c7702505（22 小時前，清交接單），沒有 task PR、沒有合入 main；pane wD:pDM 停在提示字元（上一指令 INT）。
- docs/bootstrap/ommd-watch.md 每 3 分鐘寫同一行「未發現違規」，沒有資訊量。
- 0.5.0 啟動框顯示「Welcome to Claude Code!」且右框線未對齊（SA-240 曾以冒用品牌否決；屬 SA-255 範圍）。
- 共用 NIM 金鑰 10 RPM、swe CAP=1。
**Scope:** 技術裁決與派工安排（lead 職權），不需使用者裁決。
**Acceptance Criteria:**
1. 在 Reply 定義「自舉達成」的可量測門檻（建議：swe-ommd 獨立完成一張小任務 → task_pr.py 開 PR → review PASS＋CI 綠 → 合入 main；人工介入次數、耗時一併記錄）。
2. 決定 SA-206-swe-ommd 的處置（續做／換成小任務／結束），並從 backlog 挑一張範圍小的任務給 swe-ommd 試跑；請 PM 登錄或排序（如需）。
3. 決定 ommd-watch 監控是否改為只記錄有變化的事件（流程面改動可交 coordinator 實作）。
**Notes:** 進度通知 lead 自己的流程即可；結案在 ## Reply 寫「**Done：** …」（粗體、全形冒號）。

## Reply
