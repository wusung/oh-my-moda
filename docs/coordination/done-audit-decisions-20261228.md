# Done 稽核裁決（lead，2026-12-28）

對象：/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md（2026-12-28 10:30:58，main 40b57e93b）

**結論：15 項都維持 Done，不派 swe。** 部署版為 `e88564be6`；「回歸」指 `oh-my-moda/docs/bootstrap/regress-e88564be6.md`。

## 裁決

| ID | ❌ 欄 | 核對結果與理由 |
|---|---|---|
| D-266 | ② | 與 D-267 同一張 PR #781，測試報告合寫在 `docs/test-reports/D-267.md`（見 `docs/qa/D-266.md`）。回歸 PASS 12。 |
| SA-036 | ①⑥ | `531f805` 在 main 與部署版內，改名前路徑。沒有驗收腳本，lead 以部署版實測：背景啟動、背景工作有結果、一般 `--print` 都正常。 |
| SA-042 | ①⑥ | `c68eb39` 在 main 與部署版內，改名前路徑。回歸 PASS 3。 |
| SA-044 | ①⑥ | `592f5dd` 在 main 與部署版內，改名前路徑。回歸 PASS 3。 |
| SA-045 | ①⑥ | `d17438a` 在 main 與部署版內，改名前路徑。回歸 PASS 3。 |
| SA-048 | ⑥ | `74ba778`、`905430e` 在 main 與部署版內。沒有驗收腳本，lead 以部署版實測：會話名稱以指定的前綴開頭。 |
| SA-052 | ①⑥ | `54a1b73` 在 main 與部署版內，改名前路徑。回歸 PASS 3。 |
| SA-055 | ①⑥ | `4b311e4` 在 main 與部署版內，改名前路徑。回歸 PASS 4。 |
| SA-057 | ①⑥ | `1ad8503` 在 main 與部署版內，改名前路徑。回歸列為「不在此版」，屬同一個誤判；lead 以部署版實測：加旗標時 0 個會話檔，對照組 2 個。 |
| SA-077 | ①⑥ | 實作為 `9cb15dea8`、`dfa96637a`，在 main 內，改名前路徑（backlog 備註寫的 `c5d6fc877` 是 SA-003，不正確）。回歸 FAIL 是模型端點逾時（rc=124）；lead 改用本機假端點實測，互動輸入、回覆、`/exit` 與 `-p` 都正常。 |
| SA-088 | ④ | 程式已合入並部署，回歸 PASS 12。`SA-088-swe-20261518` 沒有獨有 commit。 |
| SA-100 | ④ | 程式已合入並部署，回歸 PASS 11。殘留為 v0.8.0 的 backport 分支。 |
| SA-119 | ④ | 程式已合入並部署。回歸 FAIL 只有 check 23，PM 2026-12-25 已裁決現行行為正確，是腳本沒有跟著改。 |
| SA-180 | ④ | 程式已合入並部署（PR #609），回歸 PASS 13。殘留為舊嘗試與 backport 分支。 |
| SA-216 | ⑥ | 列於部署清單，部署版有 `--include-partial-messages`，回歸 PASS 5。 |

實測腳本：`handoff/backup/done-audit-20261228/lead-probe.py`（本機假端點、假金鑰、隔離 HOME），四項皆 PASS。

## 誤報原因與後續
- **①⑥ 誤報：** 專案 2026-12-04 改名前，程式放在 `oh-my-omda/crates`；稽核只查 `oh-my-moda/crates`。`scripts/lib-roles.sh` 的 `last_code_commit` 把同一個新路徑寫了兩次。
- **每天重複列出：** 2026-12-26 已裁決其中 6 項，但沒有依格式寫稽核時間，且當次報告沒有一起提交，腳本對不到。本次兩者都補上。
- 後續單：`handoff/DONE-AUDIT-rename-path-coordinator.md`（修稽核、清理分支）、`handoff/SA-119-script-qa.md`（改腳本）、`handoff/SA-119-note-pm.md`（更正備註）。
