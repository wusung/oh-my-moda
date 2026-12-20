**Task ID:** PR-511-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #511（分支 `pr/deployed-backport`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 38d24fa0c9a25534eac739b20cf74eecc5a9a362
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/PR.diff | 313／53 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-511/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `38d24fa0c9a25534eac739b20cf74eecc5a9a362`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-511-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 38d24fa0c9a25534eac739b20cf74eecc5a9a362
**Review：** FAIL
- scripts/py/deploy_picks.py｜實作缺陷｜`Deploy.backport()` 第一個迴圈 `key == i` 一成立就回分支，不看傳入的 commit（shas）。依 backport-register.sh 第 32／55 行，`<TaskID>-backport-v<X.Y.Z>` 是 backport 的標準命名，鍵就是 TaskID。結果：任務 X 一旦有已封存、已部署的 backport，之後 main 上 X 的任何修正合併（不在 release 線、沒有 pick）都會被 `contains()` 判成「backport <分支>」。這直接推翻 deploy_contains.py 第 3 步「全部都在＝最新修正也在」：SA-X backport 封存並部署後，SA-X 又在 main 合入修正 PR、沒有進 rc，這時 deploy_contains 印 DEPLOY-IN，規則 6 照樣派 qa 去驗不含最新修正的部署；lib-roles.sh `is_deployed`（done-audit ⑥）的 `--strict` 退路同樣誤判為已部署；acc_stale c) 的 `pd.contains`／`pt.contains` 也因此失真。修正方向：用鍵＝ID 比對時，只認登記時 main（登記檔第 5 欄）已含的 commit（`merge-base --is-ancestor c <登記時main>`），或只在 `by_key_only`（沒有 main commit）時用鍵＝ID；同時補一個測試：「鍵＝ID 的 backport 已部署，之後 main 再合入同 ID 修正 → DEPLOY-MISSING」。
- scripts/py/deploy_picks.py｜需求待釐清｜`backports()` 用 `main..head` 取分支 commit，範圍含整條 release 線（其他 backport、rc commit），不限於本分支的 commit。標題比對 `id_re` 也沒排除 revert：release 線上有 `Revert "D-062 backport: OMMD-UTF8-ERROR …"` 時，原 commit 標題仍然命中，結果仍判 IN。cherry-pick 路徑有扣掉 revert，標題路徑沒有，兩者不一致。請確認是否要把範圍限縮到 `<release 分支起點>..head`，並套用同樣的 revert 排除。

其餘部分沒有發現問題：短 sha／附註 pick 的 regex（`(?![0-9a-f])` 前綴邊界）、pick 被 revert 的排除、manifest 有清單時仍可由 pick／backport 補認、`--strict` 的 exit code（含 safe_main 例外路徑），以及 lib-roles.sh `A && B && C || D` 的退路語意，都與 commit 宣稱相符。reference 三檔（automation.md 規則 6、lifecycle.md、scripts.md）已同步更新，沒有繞過防護、憑證或備份檔。
