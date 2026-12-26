# Done 稽核裁決（lead，2026-12-25）

對象：`/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md`（2026-12-25 10:10:41，main 7eefad64e）。

**結論：6 項都維持 Done，不改回 In Progress，不派 swe。** 稽核標題寫「8 項」，但逐列核對後，未被既有裁決檔（20261220、20261223、20261224）涵蓋的 ❌ 列只有下表 6 項。另外 2 項差額無法從稽核表對應到列，已請推進器（規則 16）核對稽核的計數邏輯。

核對方式：`git merge-base --is-ancestor <commit> <rc.2／rc.3 sha>`、`git log --grep=<ID>`、`docs/test-reports/`、`docs/acceptance/` 的 PM 判定段與結尾。

| 類別 | ID | 理由 |
|---|---|---|
| ② 測試報告缺、產品已驗收 | D-091 | PM 已於 v0.11.0-rc.2（97f7a6dd2）判定 PASS（`docs/acceptance/D-091.md`）。`docs/test-reports/` 無 D-091 報告，屬流程文件缺口，不影響產品判定。缺口記錄於此，不另派 swe 補寫 |
| ② 測試報告缺、產品已驗收 | D-244 | PM 已於 v0.11.0-rc.2 判定 PASS（`docs/acceptance/D-244.md`）；PR #772（00578c6ea）是 rc.2（97f7a6dd2）的祖先。同 D-091，報告缺口記錄於此 |
| ⑦ 無獨立驗收檔，PM 核對已記錄 | REFAC-003 | 純搬移（refactor）。PM 於 2026-12-24 逐行比對、測試清單 3,876 個前後相同、CI 全過，裁定不需另行實測（見 backlog 列）。`docs/test-reports/REFAC-003.md` 存在。缺的是獨立 `docs/acceptance/` 記錄，屬 PM 文件，請 PM 補寫判定段；不改狀態 |
| ⑦ 同上 | REFAC-006 | 同 REFAC-003：PM 核對通過，測試清單 3,934 個前後相同，`docs/test-reports/REFAC-006.md` 存在；請 PM 補寫判定段 |
| ①②③⑤⑥ 追溯欄位缺、功能已在 rc.3 | SA-114 | 實作經 PR #416（merge `1c31ca652`）合入 main，`00c66170a`（rc.3）是 #416 的後代，功能已部署。qa 驗收 `c255723cb`、PM 判定 PASS `d17158a84`（2026-12-25，rc.3）。稽核欄位以任務 ID 比對 commit，找不到實作 commit 是追溯問題，不是未完成 |
| ⑦ 判定段不在檔尾 | SA-314 | `docs/acceptance/SA-314.md` 第 32 行有 `## PM 判定（2026-12-25）：ACCEPTANCE PASS`，之後接 qa 補述段（第 68 行）。backlog 2026-12-25 PM 驗收 PASS、Deployed→Done。請 PM 在檔尾補一行 ACCEPTANCE 結論，供稽核讀取；不改狀態 |

**範圍說明：** 上表 6 項是稽核表中「未被既有裁決檔涵蓋」的 ❌ 列。其餘 ❌ 列（例如 D-014、D-017、D-029、D-160、SA-007、SA-059、SA-131 等，註記「已裁決維持 Done」）依 `done-audit-decisions-20261220.md`、`20261223.md`、`20261224.md` 維持。另有 ④（殘留分支）標 ❌ 而未註記裁決的列（例如 D-067、D-077、SA-088、SA-100、SA-180），本次未逐項核對，不在本檔裁決範圍，需另行處理。

**後續（不阻擋 Done）：** (1) PM 補 REFAC-003、REFAC-006、SA-314 的判定段；(2) D-091、D-244 的測試報告缺口記入流程改善清單。
