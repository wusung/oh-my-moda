**Task ID:** PR-750-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #750（分支 `pr/docs-inner-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d37b34f28bbb27152f11d133e136d7fb2c577f2f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/PR.diff | 520／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d37b34f28bbb27152f11d133e136d7fb2c577f2f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-750-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d37b34f28bbb27152f11d133e136d7fb2c577f2f
**Review：** PASS

摘要：已讀完整份 diff（14 檔），靜態審查，未執行測試（review tab 沒有 Bash）。改動達成 commit 宣稱的目的：內層 `oh-my-moda/docs/{notes,qa,test-reports,releases,batches}/` 新增檔案由 path-typo-guard、git pre-commit、task_guard 規則 6 三處共用 `inner_docs_guard.py` 擋下，理由附外層路徑；改既有檔、刪除、移出內層放行。hook 在 python 失敗時擋下（fail-closed）；合併／cherry-pick／revert 帶入的既有檔不算新增；規則 6 使用的 `diff_entries` 為 `--no-renames`、欄位順序相符。前幾輪的註解、fd 重導向、續行、here-string、`$((1<<n))` 在程式與單元測試中都有對應處理。

文件核對：guards.md 對 `pr/*` 自動合併類別的更正與 `pr_policy.PR_AUTO_REASONS` 一致；lifecycle.md「讀取端兩層都找」與 lib-roles.sh、work_audit.py、swe-redo-start.sh 一致；reference 檔已同步。自動檢查列出的疑似憑證 4 處是規則說明的路徑字樣與 hooks-test.sh 既有測試行，本 PR diff 未新增憑證值。

不擋合併的觀察：`_args` 不略過 shell 保留字，`for …; do cp a <內層>/; done`、`then touch <內層>/x`、`{ cp …` 的指令名會判成 `do`／`then`／`{`，hook 層漏擋（重導向寫法仍會擋）；`(echo x)>檔` 這種右括號緊接 `>` 的寫法也漏擋。檔頭已聲明 hook 只做詞法判斷，這類新增檔在 commit 時仍由 pre-commit 擋、task PR 由規則 6 擋，因此不列為缺陷；可在後續 PR 把保留字加入略過清單。
