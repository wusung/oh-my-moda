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

**AC-1：自舉達成可量測門檻。**
「自舉達成」定義：swe-ommd 獨立完成一張最小試跑任務（不改共用檔、不進主系統），在自己的 worktree 以 `cargo check` 驗證後 commit（訊息含 Task ID），再由 qa/platform 在已部署 ommd 執行檔上做 BOOT-PROBE 驗證（S1–S9），人工介入次數與耗時記錄於 handoff/BOOT-PROBE-qa.md。宜於 ommd 能獨立完成 `ommd --help` / `--version` 與一個小型 Read→Edit→Write→commit 循環且 CI 綠後，視為自舉門檻達標。現階段 ommd 僅在 swe-ommd 試跑，尚未達「獨立開發並合入 main」的自舉。

**AC-2：SA-206-swe-ommd 處置。**
結束 SA-206-swe-ommd 這輪試跑（HEAD c7702505，worktree clean，pane wD:pDM 停在 REPL 提示字元，4 天無 task PR、無合入 main）。不新派 backlog 功能任務給 swe-ommd（UI-GAP-0.5.0 等已明確「不派 swe-ommd」，且 swe-ommd 成果不進系統）。改由 qa/platform 對已部署 ommd（0.5.0）在沙盒做 BOOT-PROBE 驗證（S1–S9），報告交 lead。若 PM 登錄適合 swe-ommd 的極小唯讀試跑任務，另行派工。

**AC-3：ommd-watch 監控。**
ommd-watch 改為「僅在發現違規或狀態變化時記錄」，不再每 3 分鐘寫重複的「未發現違規」。流程面改動（scripts/ommd-watch-monitor.sh）交 coordinator 依規則送 PR；lead 僅做技術決定，不自行改腳本。

**Done：** BOOTSTRAP-GATE-lead 已結案。AC-1 已定義「自舉達成」可量測門檻；AC-2 已結束 SA-206-swe-ommd 這輪試跑、不新派功能任務、改由 qa/platform 做 BOOT-PROBE；AC-3 已決定 ommd-watch 改為僅記錄有變化的事件、腳本改動交 coordinator 送 PR。
