**Task ID:** PR-87-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #87（分支 `pr/conflict-unknown`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 6f868abdd59d0310b46eeb5f3b86699a2aa20143
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-87/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-87/PR.diff | 11／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-87/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-87/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-87/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6f868abdd59d0310b46eeb5f3b86699a2aa20143`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-87-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6f868abdd59d0310b46eeb5f3b86699a2aa20143
**Review：** PASS

本 PR（pr/conflict-unknown）僅處理 GitHub mergeable 回 UNKNOWN（延遲計算）時以本機 git merge-tree 判定衝突（#37 狀態來回跳），三檔改動對應一致：scripts/py/pr_merge.py 在 task_flow 取得 mergeable 後，對 ""／UNKNOWN 再以 `git merge-tree --write-tree --no-messages <base> <head>` 回傳碼 1 判定（僅真正衝突升 CONFLICTING，128 等錯誤不誤判），既有 mg == "CONFLICTING" 等待分支與後續 mg != "MERGEABLE" 等待邏輯不變；.claude/skills/oh-my-moda-workflow/reference/scripts.md 的 pr-merge 規格表同步註記該 UNKNOWN 本機判定；scripts/tests/test_task_merge.py 新增 test_unknown_mergeable_local_conflict，覆蓋「UNKNOWN 且本機可合併不誤判衝突」與「UNKNOWN 且本機衝突正確判定 PR WAIT ... conflict」。核對：ctx.git 回傳 (rc, out, err)，[0] 為退出碼，與 pr_lib.py:410 sync_main 與 pr_policy.diff_base 既定用法一致；merge-tree --write-tree 兩參數形式為 repo 既定模式，--no-messages 合法；diff_base 無 origin/main 時回落 main，測試環境無遠端亦正確。未刪除既有行為、未繞過 merge-guard／CI／權限閘門，無憑證或憑證路徑、無備份暫存檔、無衝突標記；checks.md 列出的三檔皆為本 PR 所改，無額外檔。無實作缺陷，無需求待釐清。
