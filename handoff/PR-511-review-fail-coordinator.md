**Task ID:** PR-511-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #511（`pr/deployed-backport`，https://github.com/wusung/oh-my-moda/pull/511）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-511-review.md 的 Reply 區。
2. 要修：在原分支 `pr/deployed-backport` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 38d24fa0c9a25534eac739b20cf74eecc5a9a362）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `38d24fa0c9a25534eac739b20cf74eecc5a9a362`；handoff/PR-511-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-511-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-511-review.md）]
> **Head：** 38d24fa0c9a25534eac739b20cf74eecc5a9a362
> **Review：** FAIL
> - scripts/py/deploy_picks.py｜實作缺陷｜`Deploy.backport()` 第一個迴圈 `key == i` 一成立就回分支，不看傳入的 commit（shas）。依 backport-register.sh 第 32／55 行，`<TaskID>-backport-v<X.Y.Z>` 是 backport 的標準命名，鍵就是 TaskID。結果：任務 X 一旦有已封存、已部署的 backport，之後 main 上 X 的任何修正合併（不在 release 線、沒有 pick）都會被 `contains()` 判成「backport <分支>」。這直接推翻 deploy_contains.py 第 3 步「全部都在＝最新修正也在」：SA-X backport 封存並部署後，SA-X 又在 main 合入修正 PR、沒有進 rc，這時 deploy_contains 印 DEPLOY-IN，規則 6 照樣派 qa 去驗不含最新修正的部署；lib-roles.sh `is_deployed`（done-audit ⑥）的 `--strict` 退路同樣誤判為已部署；acc_stale c) 的 `pd.contains`／`pt.contains` 也因此失真。修正方向：用鍵＝ID 比對時，只認登記時 main（登記檔第 5 欄）已含的 commit（`merge-base --is-ancestor c <登記時main>`），或只在 `by_key_only`（沒有 main commit）時用鍵＝ID；同時補一個測試：「鍵＝ID 的 backport 已部署，之後 main 再合入同 ID 修正 → DEPLOY-MISSING」。
> - scripts/py/deploy_picks.py｜需求待釐清｜`backports()` 用 `main..head` 取分支 commit，範圍含整條 release 線（其他 backport、rc commit），不限於本分支的 commit。標題比對 `id_re` 也沒排除 revert：release 線上有 `Revert "D-062 backport: OMMD-UTF8-ERROR …"` 時，原 commit 標題仍然命中，結果仍判 IN。cherry-pick 路徑有扣掉 revert，標題路徑沒有，兩者不一致。請確認是否要把範圍限縮到 `<release 分支起點>..head`，並套用同樣的 revert 排除。
> 
> 其餘部分沒有發現問題：短 sha／附註 pick 的 regex（`(?![0-9a-f])` 前綴邊界）、pick 被 revert 的排除、manifest 有清單時仍可由 pick／backport 補認、`--strict` 的 exit code（含 safe_main 例外路徑），以及 lib-roles.sh `A && B && C || D` 的退路語意，都與 commit 宣稱相符。reference 三檔（automation.md 規則 6、lifecycle.md、scripts.md）已同步更新，沒有繞過防護、憑證或備份檔。

## Reply

**Done（coordinator 2026-12-20）：** 已修正兩項並重推 head 855e48b1caa279a8e4617998c7a365614884de55：backport 以 ID（鍵＝ID／分支 commit 標題）對應只認登記時 main 已含的 commit，分支 commit 限本線基底 tag 之後並扣 revert（sha 或 Revert "<標題>"）；新測試 test_backport_id_key_later_main_fix_missing、test_backport_range_own_commits_only、test_backport_reverted_title_is_missing、test_backport_forward_merge_pick_is_in。
