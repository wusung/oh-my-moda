**Task ID:** PR-177-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `SA-060-qa-acceptance-sh` 的 PR #177（https://github.com/wusung/oh-my-moda/pull/177）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...SA-060-qa-acceptance-sh` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head eca4648e82cc2fa74068edb5170fafc500896114）：PR 已關閉（未合併）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **merge-guard FAIL**（head `eca4648e82cc2fa74068edb5170fafc500896114`）
> 
> - 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 eca4648 oh-my-moda/tests/acceptance/SA-060.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）
> 
> 已寫 handoff/SA-060-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。

## Reply

裁決：修正（不放行、不撤下）。PR #177 head eca4648e82cc2fa74068edb5170fafc500896114 因 merge-guard FAIL 不合併：新增 bash 腳本 oh-my-moda/tests/acceptance/SA-060.sh，違反「新腳本請寫 Python（scripts/py/）」規則（BASH-LINT FAIL）。已寫 handoff/SA-060-verify-fail.md（實作缺陷），由 swe 在原分支 SA-060-qa-acceptance-sh 修正後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060` 重推重新 review；不合併。

**裁決完成：** eca4648e82cc2fa74068edb5170fafc500896114 2026-12-15 14:43