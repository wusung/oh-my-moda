**Task ID:** PR-803-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #803（分支 `pr/review-parallel3`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 511e6ac4700d5b0e2f2762af2b50a3ee9713177e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-01.diff | 1114／348 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `511e6ac4700d5b0e2f2762af2b50a3ee9713177e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-803-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 511e6ac4700d5b0e2f2762af2b50a3ee9713177e
**Review：** PASS

核對範圍：PR 全部 diff（PR.part-00.diff 1501 行、PR.part-01.diff 732 行）、checks.md 與 files.txt，以及上一輪 FAIL（ac19f2cc／0bbd32f1／282ca535）的三組退回意見。(a) 同 PR 不同 head 的分頁：reserve_tok 回 pr_busy 拒絕預留，新 head 等舊分頁關閉。(b) 預留逾時：bind 只改 token 相符的那一筆，token 失效即 fail closed 並關閉剛建的 tab，建置中由 keep_alive 續約。(c) scripts.md 的合併殘留標記與舊 review_tab 列已移除，diff 新增行無衝突標記。scripts-e2e 相關的 fixture 白名單（review_state.py）與 pr-flow J 段的 pump.sh 接線比對已同步。`.review-started.lock`、`.review-started.tmp` 落在 docs/coordination/.*，已被 .gitignore 排除。憑證命中（pr_lib.py:101、review_start.py:47、hooks-test.sh:789-790）不在本 PR 的 diff hunk 內，屬既有規則字串或測試 fixture。checks.md 的資源類／策略面路徑為「無」，本 PR 未改 hooks、git-guard、merge-guard、權限設定。review-running 語意改為「沒有空位」，lib-roles.sh 與 pump.sh 批次閘門 `! review_running` 的用途一致。非阻擋：review-start.sh 第 4 行用法註解未列 --reserved／--tok=。本次為唯讀審查，未執行測試，判定依 diff 與 reference 文件讀取結果。
