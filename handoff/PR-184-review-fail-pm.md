**Task ID:** PR-184-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `SA-214-qa-acceptance` 的 PR #184（https://github.com/wusung/oh-my-moda/pull/184）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...SA-214-qa-acceptance` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head ff25a5e4847ba37cd5700986b2203bf9ee2d0d62）：PR 已關閉（未合併）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **merge-guard FAIL**（head `81df516a76676444836f3c18ff2f779362dd9267`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-011-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 已寫 handoff/SA-214-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **review agent FAIL**（head `99d47d0a32706aafe13b292a11db88a839ddb634`）
> 
> - SA-214｜實作缺陷｜合併單明文「task PR 不得改 handoff/」，惟本 PR 異動 14 個 handoff/ 檔案，其中竄改他人任務交接單（CC-ALLTOOLS-merge-platform.md 由 PR #170 內容替換為 #174；SA-011-merge-platform.md 由 #175 替換為 #182；MAIN-SYNC-FAIL-coordinator.md 改同步紀錄；新增 PR-174-review.md、PR-175-review.md、SA-011-swe-20261432/35/37/39.md、SA-011-verify-fail.md、TAS
> 
> 已寫 handoff/SA-214-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `d8aa6587639678904a50974148cdadd9470a9795`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-011-merge-platform.md handoff/SA-214-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> - 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 d8aa658 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）
> 
> 已寫 handoff/SA-214-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `308fc2d97e786dd36f972ca176da1cb1e25bc40e`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/LEAD-dispatch-20261215-lead.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> - 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 d8aa658 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）
> 
> 退回 swe 修正已達 3 輪上限：不再自動重派，已交 lead 裁決（handoff/SA-214-round-limit-lead.md）；不合併。
> [comment wusung] **merge-guard FAIL**（head `5017c18f85f1c976a03b81081a433dd66c0e08be`）
> 
> - crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/LEAD-dispatch-20261215-lead.md handoff/MAIN-SYNC-FAIL-coordinator.md handoff/PR-163-done-platform.md handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-011-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 已寫 handoff/SA-214-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `ea369b162b35b6f7cb61fb136fb7b3f8365c08f2`）
> 
> - crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 
> 已寫 handoff/SA-214-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `916ee33c8707fa2aa6ca7a14aa1c7c6a45433b35`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-066-merge-platform.md handoff/SA-214-merge-platform.md handoff/SA-214-round-limit-lead.md handoff/SA-214-verify-fail.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 退回 swe 修正已達輪數上限（自動續做後仍未通過）：不再自動重派，已交 lead 裁決（handoff/SA-214-round-limit-lead.md）；不合併。
> [comment wusung] **review agent FAIL**（head `384a0136073bc5c6f70e349af0e177860ea63352`）
> 
> - SA-214｜實作缺陷｜PR 淨異動含非本任務檔案:docs/bootstrap/ommd-watch.md 追加 SA-060/D-026 watch log、docs/notes/swe/SA-085.md、docs/qa/SA-085.md、docs/test-reports/SA-085.md（皆為 SA-085 任務內容），與合併單宣稱「僅異動 SA-214 筆記」且「非本任務異動已還原至 main」不符；純文件任務不應帶入其他任務筆記與 watch log。須以 `git checkout main -- <檔>` 還除非 SA-214 檔案後僅保留 docs/notes/swe/
> 
> 已寫 handoff/SA-214-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] 關閉理由：SA-214 PR #184 第 10 次退回，CONFLICTING 與 main 衝突，舊分支 SA-214-swe-20261310/SA-214-qa-acceptance 衝突累積導致空轉，無 swe tab 在修。lead 裁決 (a)：關 PR，從最新 main 開新分支、派新 swe 重做。
> （pr_close.py；使用者 2026-12-13 授權 agent 關閉非資源／決策 PR）
> [review agent 判定（handoff/PR-184-review.md）]
> 
> **Head：** 384a0136073bc5c6f70e349af0e177860ea63352
> **Review：** FAIL
> - SA-214｜實作缺陷｜PR 淨異動含非本任務檔案：docs/bootstrap/ommd-watch.md 追加 SA-060/D-026 watch log、docs/notes/swe/SA-085.md、docs/qa/SA-085.md、docs/test-reports/SA-085.md（皆為 SA-085 任務內容），與合併單宣稱「僅異動 SA-214 筆記」且「非本任務異動已還原至 main」不符；純文件任務不應帶入其他任務筆記與 watch log。須以 `git checkout main -- <檔>` 還除非 SA-214 檔案後僅保留 docs/notes/swe/SA-214.md，並產生新 head 重推。（註：docs/bootstrap/ommd-watch.md:1-2 的 openai-key 為預存標題行，非本 PR 新增，不列為本次缺陷。）

## Reply

**裁決：** 修正（實作缺陷）。最新一段（head ff25a5e4847ba37cd5700986b2203bf9ee2d0d62，對應 review 段 head 384a0136）為 review agent FAIL：PR 淨異動含非本任務檔案 docs/bootstrap/ommd-watch.md（SA-060/D-026 watch log）、docs/notes/swe/SA-085.md、docs/qa/SA-085.md、docs/test-reports/SA-085.md（皆為 SA-085 任務內容），與合併單宣稱「僅異動 SA-214 筆記」不符；純文件任務不應帶入其他任務筆記與 watch log。

可修正：以 `git checkout main -- <檔>` 還原非 SA-214 檔案，僅保留 docs/notes/swe/SA-214.md，產生新 head 重推；不屬需求待釐清，無需協同 SA。main 無變動，PR 未合併，不自行 gh pr merge/close（交 lead/使用者依 pr-merge.sh 流程處理）。

**裁決完成：** ff25a5e4847ba37cd5700986b2203bf9ee2d0d62 2026-12-16 23:47:11