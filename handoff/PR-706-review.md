**Task ID:** PR-706-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #706（分支 `pr/audit-empty-login`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f4987f810cd4f2e89e54e817e807277a5d6205f7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-706/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-706/PR.diff | 29／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-706/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-706/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-706/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f4987f810cd4f2e89e54e817e807277a5d6205f7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-706-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f4987f810cd4f2e89e54e817e807277a5d6205f7
**Review：** FAIL
- scripts/py/work_audit.py｜實作缺陷｜帳號查不到時改設 `f.prs=None`，但 `audit_merges` 的 PR 紀錄分支條件是 `L.BODY_MARK in read(path) and f.prs is not None`（main 版第 476 行，本 PR 未改），因此開著的 task PR 紀錄會略過該分支往下走。`.pump/hold-batch` 存在（線上現況：該檔存在）且分支在本機未合入、沒有較新的 verify-fail 時，落到第 504～507 行，直接判 ORPHAN「此合併單沒有 task PR：跑 migrate_merge_tickets.py」，pump 隨即推 coordinator。原本的誤報是 lead 項、超過 merge 門檻才推；改後是不等門檻的 ORPHAN，誤報沒有消除，只是換了文字，也不符合「本輪不稽核 PR」。修法：`f.prs is None` 且含 BODY_MARK 的紀錄本輪略過（或判 QUEUED 註明 gh 資料不可用），不得進入 hold／platform 分支。
- scripts/tests/test_work_audit.py｜實作缺陷｜`test_empty_login_skips_pr_audit` 沒有建立 `.pump/hold-batch`，且只斷言不含「沒有 OPEN PR」，所以測不到上述誤報。修法：加 hold-batch 存在的情境，斷言 report、pump、jsonl 都不把 SA-9 判為 ORPHAN／STALE，輸出也不含 migrate_merge_tickets.py。

摘要：以靜態閱讀判定，未執行測試（本 tab 只讀）。不寫入、不採用空帳號快取的部分正確，reference/scripts.md 已同步；未見無關改動、繞過防護或憑證外洩。`f.prs is None` 落入 hold 分支的路徑在 main 已存在（gh pr list 失敗且無快取時），本 PR 讓帳號查不到的情況也走進去，請一併修正。
