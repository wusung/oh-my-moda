**Task ID:** PR-315-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #315（分支 `pr/acc-stale-task-merge`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 69af9f0b6937f6945b5d827c7eda4f8ab3e25187
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-315/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-315/PR.diff | 304／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-315/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-315/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-315/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `69af9f0b6937f6945b5d827c7eda4f8ab3e25187`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-315-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 69af9f0b6937f6945b5d827c7eda4f8ab3e25187
**Review：** PASS

審查摘要：已逐讀 PR.diff（9 檔，+304/−16）、checks.md 與 files.txt，並核對 scripts/py/acc_stale.py、scripts/py/qa_gate.py、scripts/lib-roles.sh、scripts/pump.sh 與 .claude/skills/oh-my-moda-workflow/reference/{automation,lifecycle,scripts}.md。判定依據：新增 acc_stale.py 實作「驗收過期」判定（a) 主分支非 merge crates commit 標題帶該 Task ID 且比驗收檔最後 commit 新；或 b) 該任務 <ID>-swe-… 分支的 PR 合併（Merge pull request #N from <owner>/<ID>-swe-…，ID 精確比對）比最後一輪 qa 實測新，且合併本身未改動該驗收檔；最後一輪 qa 實測＝「## 重驗」段數達到目前段數的最早 commit，PM 僅補判定行不重設此時間；過期後舊 PASS／FAIL 不再用於標 Done／Redo，改派 qa 重驗）。lib-roles.sh acc_stale 改為呼叫 acc_stale.py（stale 回 0、非 stale 回 1）；qa_gate.py accepted 改為 acc_stale.check == "fresh"，與 shell 函式行為一致（無驗收檔亦不 accepted）。pump.sh 規則 6 與三份 reference 說明已同步更新，與實作對應（過期條件、重驗段數定義、合併攜驗收檔不算）。新增 scripts/tests/test_acc_stale.py 8 個案例（含 SA-07/SA-073/SA-0730 ID 邊界、重驗段數與後續 PM 判定、合併攜驗收檔、舊標題帶 ID 程式 commit、plan 輸出 ACC-PLAN n/m）與 test_qa_gate.py 新增案例，邏輯皆可在新實作下成立。
未發現邏輯錯誤、錯誤被吞掉、引號/跳脫問題、已刪除既有行為、無關改動、防護繞過（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、備份／暫存檔；未觸碰資源類／策略路徑 scripts/py/pr_policy.py，故不屬「資源類／策略面」改由使用者 GitHub 合併的範疇。
建議 PASS → platform 以 merge commit 合入 main。
