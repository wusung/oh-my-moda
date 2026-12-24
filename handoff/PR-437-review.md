**Task ID:** PR-437-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #437（分支 `pr/swe-facts-stage-order`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 824d338a398483409c81133167c7ae55c8400b96
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-437/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-437/PR.diff | 255／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-437/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-437/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-437/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `824d338a398483409c81133167c7ae55c8400b96`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-437-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 824d338a398483409c81133167c7ae55c8400b96
**Review：** PASS

摘要：兩個 commit 的宣稱都已達成。e01471bc8 把 swe_facts.facts 的規則順序改成「已合入 → PR 紀錄 Head＝分支 HEAD → 退回 head／mtime」。已合入的判定要求 record_points_to 屬本分支，而且 n==0 或紀錄 Head＝HEAD。opened 要求紀錄屬本分支、無未提交改動、Head 一致、退回檔不比紀錄新，而且不是「HEAD＝退回 head 卻沒以說明修好」。label_fixed 只在退回檔最後一段是 merge-guard 退回、引用原因每一行都屬純文件／大量刪除、紀錄比退回檔新且說明含對應標記時才成立，判定保守。沒有 worktree 時，已合入的 done 退路（handoff/ 或 handoff/archive/）也要求紀錄屬本 swe 分支，或屬 mr 且 handed()。已核對 task_pr.py 寫的「**Head：**」、pr_merge.py:760 寫的「**已合入：**」，以及實際 verify-fail 檔的「（head …）」與「> 原因」行，格式都與新 regex 相符。824d338a3 把 RE_DOC_ONLY／RE_BIG_DEL 原樣搬到 pr_lib，task_guard 改成引用。pr_lib 頂層只有標準庫和常數，task_guard 匯入 pr_lib 不會循環，CI 單獨執行也沒有副作用；swe_facts 不再 import task_guard，符合修 hooks-test E2E 的目的。reference/scripts.md 已同步更新。新測試 13 例涵蓋三類誤判，以及「沒有標記、原因不屬標記類、退回檔較新、紀錄屬別的分支、HEAD 有新 commit、有未提交改動」等反向情況。沒有繞過防護，也沒有備份檔或無關改動。自動檢查標出的 pr_lib.py:100 疑似憑證是既有 docstring（SA-206-swe-…分支名），不在本 diff 內，屬誤報。不影響判定的小問題：task_guard.py 移除 regex 後 `import re` 可能已沒有用到；archive 只比對 `<tid>-merge-platform.md` 這個確切檔名，main_broken.py 用的是 `merge-platform*.md` 樣式，帶後綴的歸檔名會退回原本的 start 判定，屬保守遺漏。
