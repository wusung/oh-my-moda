**Task ID:** PR-355-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #355（分支 `pr/ci-shared-fail`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e53efa34241eeb7c11bff2ef4915f29a96b696bf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-355/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-355/PR.diff | 182／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-355/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-355/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-355/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e53efa34241eeb7c11bff2ef4915f29a96b696bf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-355-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e53efa34241eeb7c11bff2ef4915f29a96b696bf
**Review：** PASS

本 PR（單一 commit cffbb4fef）實作「多分支共同的 CI 測試失敗不算 PR 的錯」：scripts/py/main_broken.py 新增 shared_fail／other_failed_runs／run_fail_tests／shared_ticket／_cached 與 SHARED_HOURS=24／SHARED_BRANCHES=2／SHARED_MAX_RUNS=6／SHARED_TICKET；pr_wait 在 PR 與 main 失敗不相同時，會查本 repo 最近 pull_request run 中其他 head 分支是否有相同失敗測試鍵（≥2 個不同分支含本 PR、24 小時內、最多查 6 個 run），成立則回傳 WAIT、寫 .pump/main-broken-<n>（main 欄為 shared）並追加寫入 handoff/CI-shared-fail-lead.md（同一 run 不重複追加）；main 修好或超過 24 小時後不再成立，照舊退回並附 green_hint。green_hint 會依 shared 標記調整提示。pr-land.sh 與 pr_merge.py 經現有 pr_wait 呼叫路徑納入此判定（不退回、不寫 verify-fail、不通知作者），未成立時維持原有 FAIL／退回行為，未繞過 hooks／merge-guard／權限設定。文件已同步更新：lifecycle.md §3.11 增 A2 條、scripts.md pr-land.sh／main_broken.py 兩列、pr_merge.py 與 main_broken.py 標頭註記。scripts/tests/test_main_broken.py 新增 Shared 類別三測試（共同失敗 WAIT＋交接單去重、非共同失敗照舊退回、write=False 與無 branch 不寫檔），邏輯與實作一致。未發現憑證或憑證路徑外洩、備份／暫存檔、衝突標記、刪除既有行為或無關改動。
