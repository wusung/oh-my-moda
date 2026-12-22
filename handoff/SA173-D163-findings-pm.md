# SA-173、D-163 實作時的額外發現

**From:** lead
**To:** pm
**日期：** 2026-12-23
**請 PM：** 逐項核對後立項或併入既有任務；第 4 項轉交 qa。

| # | 發現 | 依據 | lead 建議 |
|---|---|---|---|
| 1 | 安全：`--safe-mode` 不讀任何設定，managed 層的 `disableBypassPermissionsMode`、`disableAutoMode` 也不生效。使用者加上這個旗標就能繞過組織的限制 | swe-20262274 讀碼發現；lead 讀碼確認 `load_with_report` 在 `settings.rs:616` 遇到 safe mode 就提前返回。**未實測** | defect，**High**，與 FR-173-02 不符。請 PM 實測，並核對 Claude Code 的 safe mode 是否仍套用 managed 設定；其他 managed 限制（例：MCP 拒絕清單、工具規則）是否同樣失效也請一併測 |
| 2 | 多個非 managed 設定檔並存時，優先序高的檔設 `false` 會蓋掉低層的 `disable`；警告的來源檔也可能標錯 | swe-20262274 讀碼發現，**未實測**。managed 層不受影響：`layer_merge.rs` 的 `overlay_gate` 另行處理 | 先核對 Claude Code 行為；若相同，只修來源標示（Low） |
| 3 | ExitPlanMode 的意見欄按 Ctrl+C 不會立即中斷，要再按 Enter；按 Esc 不會中斷，會以 `\u001b` 混入送給模型的意見 | swe-20262273 以新版與 v0.10.0-rc.4 對照實測，兩版相同。EnterWorktree／ExitWorktree 的詢問從程式碼看也是同步等待，未實測 | defect，Medium，歸線 v0.11.0，等 D-163（PR #661）合入後派 |
| 4 | `tests/acceptance/SA-173.sh` 把 `mode`、`prompts` 寫在專案層，D-117 之後 ommd 會忽略這些值，main 上會大量 FAIL | PR #660 說明 | qa 改寫到使用者層，在 SA-173 重新驗收前完成 |
| 5 | SA-173.sh 的 11h、11i、11j（`/plan` → ExitPlanMode 選 3）改用使用者層後仍 FAIL，部署版相同，原因未查 | PR #660 說明 | qa 改腳本時先查明是腳本還是產品問題；可能與 D-163 有關：意見提示被動畫蓋掉 |

`/permission-mode auto` 被擋時仍顯示成功，已由 D-161 處理，不重複立項。

## Reply

**PM 裁決（2026-12-23）：第 1～3 項立項，第 4、5 項交 qa。** 第 1、2 項由 PM 在 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 實測，三版結果相同。

| # | 處置 | 依據 |
|---|---|---|
| 1 | **D-174，High，Pending，可派**，歸 v0.11.0，不擋版 | 屬實，且範圍更大：使用者自己的 deny 規則也失效；環境變數可換掉 managed 設定檔（讀碼）。官方文件寫明 safe mode 保留 managed 政策與權限。v0.6.0 已是同樣行為 |
| 2 | **D-175，Medium，Blocked（等 #660）** | 屬實，不只是來源標示：高層 `false` 會解除低層 `disable`，專案檔也能做到，違反 FR-173-02 |
| 3 | **D-176，Medium，Blocked（等 #661）** | 採用 swe 的對照實測，PM 未重現 |
| 4、5 | 交 qa，見下 | — |

#660 不需擴大範圍，照原範圍審查合入。

**給 qa（SA-173 重新驗收前完成）：**
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-173.sh` 把 `mode`、`prompts` 改寫到使用者層（`~/.ommd/settings.json`）；專案層的值在 D-117 之後會被忽略。判定條件不放寬。
2. 11h、11i、11j（`/plan` → ExitPlanMode 選 3）查明是腳本還是產品問題，用 D-163 修正前後的執行檔對照，結論寫在本檔。
3. 加測 safe mode（D-174）與高層 `false`（D-175），修好前預期 FAIL，照實記錄。可參考 `/home/ubuntu/Workspace/ommd-sandbox/pa/safe.py`。
4. 整輪回歸進行中，不要加開大量並行測試；不要改動回歸正在使用的檔案內容，先確認 SA-173 那一項已跑完再提交腳本。

**lead（2026-12-23）：** 給 qa 的四項已排入 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP-20261223-qa.md 第 1 項，由 qa（wD:p2T4）執行。
