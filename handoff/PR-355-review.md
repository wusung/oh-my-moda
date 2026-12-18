**Task ID:** PR-355-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #355（分支 `pr/ci-shared-fail`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** cffbb4fef98e222aebf403d1d46e2771b37a6c6a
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cffbb4fef98e222aebf403d1d46e2771b37a6c6a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-355-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cffbb4fef98e222aebf403d1d46e2771b37a6c6a
**Review：** PASS

本 PR 實作「多分支共同失敗不算 PR 錯」：`scripts/py/main_broken.py` `pr-wait` 在 PR CI 失敗與 `main` 不同時，查本 repo 最近 24 小時內其他 head 分支的失敗 pull_request run（各最新一筆、最多 6 筆、以 run id 快取 `.pump/run-fail-<run>`），以 `ci-result.sh --sha <head> --timeout 0` 取各 run 的 FAILED 鍵；PR 的 `tests=`／`NEWFAIL` 鍵每一個都在 ≥2 個不同分支（含本 PR）失敗時，回傳共同失敗 WAIT（不退回、不寫 verify-fail、不算輪數、不通知作者），寫 `.pump/main-broken-<n>`（main 欄 `shared`）、新增／追加 `handoff/CI-shared-fail-lead.md`（同一 run 不重複追加），`green_hint` 對 `shared` 欄位作區分。`pr-land.sh` / `pr_merge.py` 分支於 WAIT 路徑已同步註記；`lifecycle.md`、`scripts.md` reference 檔已同步補文；`scripts/tests/test_main_broken.py` 新增 `Shared` 類四筆測試（共同失敗寫單與去重、非共同失敗、超過 24 小時、無 `branch=`／`write=False`），靜態追蹤與 mock 介面均相容（`parse_ci` 以 `FAILED` 行組成 `tests`、`same_as_main` 主為 `pass` 時不相同、`shared-ticket` dedup 以「run <id>：」判定）。

判定依據：與 `docs/coordination/.review/PR-355/checks.md` 自動檢查一致（無備份／暫存檔、無衝突標記、無憑證疑慮、非 crates/ 改動皆與任務相關）；與 commit 訊息「main_broken：多分支共同的 CI 測試失敗不算 PR 的錯」及 `lifecycle.md` §3.11 新增規格一致；未發現正確性缺陷，未刪除既有行為，無無關改動，未繞過 hooks／git-guard／merge-guard／權限設定。
