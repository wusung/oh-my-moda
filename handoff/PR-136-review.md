**Task ID:** PR-136-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #136（分支 `pr/merge-unknown-local`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 373e75da26423b67844e320654d27b6ee4a07b1d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-136/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-136/PR.diff | 11／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-136/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-136/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-136/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `373e75da26423b67844e320654d27b6ee4a07b1d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-136-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 373e75da26423b67844e320654d27b6ee4a07b1d
**Review：** PASS

三項改動皆達到 commit 宣稱目的，且未引入缺陷：
1. scripts/py/pr_merge.py：GitHub 回傳 mergeable=""／UNKNOWN 時，以本機 `git merge-tree --write-tree --no-messages <base> <head>` 判定；可合併（exit 0）視同 MERGEABLE 進入 review 流程，衝突（exit 1）仍回 CONFLICTING 並 PR WAIT，不代解；既有 merge-guard、CI（ci-result.sh --require scripts-e2e,lint、以 run id 為鍵）、review_verdict、user-merge 分級，以及 gh pr merge 由 pr-merge.sh／GitHub 端把關，皆保留，無繞過防護。
2. scripts/py/pr_pump.py：僅變更 platform 推播訊息文字，改為「本則訊息只跑一次，之後再推同一 PR 是新一輪，WAIT 原因可能已解除，要再跑不要以「已跑過」略過」，仍保留「不要直接 gh pr merge」閘門提醒。
3. scripts/tests/test_task_merge.py：新增 test_unknown_mergeable_local_clean_approves（UNKNOWN＋本機可合併＋review PASS → PR APPROVED #60），與既有 test_unknown_mergeable_local_conflict（UNKNOWN＋本機衝突 → PR WAIT conflict）並行；測試框架以真實 git 執行 merge-tree，行為一致。

未發現正確性 bug、錯誤被吞掉、引號／跳脫問題、刪除既有行為、無關改動、憑證外洩、備份／暫存檔或衝突標記；流程行為變更限於 pr_merge 的 mergeable 判定，docs/coordination 與 .claude reference 中的 merge-tree 記載為 main_sync 同步邏輯，與此處 PR mergeable 判定無關，無需同步更新。建議 PASS，platform 以 pr-merge.sh 用 merge commit 合併。
