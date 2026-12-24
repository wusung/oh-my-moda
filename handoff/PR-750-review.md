**Task ID:** PR-750-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #750（分支 `pr/docs-inner-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** af53916137419ef47d074db722d2602caf9c6758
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `af53916137419ef47d074db722d2602caf9c6758`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-750-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** af53916137419ef47d074db722d2602caf9c6758
**Review：** PASS

摘要：diff 全部讀完（14 檔，+520／−17），只做靜態閱讀，未執行測試（review tab 沒有 Bash），測試結果以 CI 為準。改動符合 commit 宣稱：path-typo-guard、git pre-commit、task_guard 規則 6 共用 inner_docs_guard.py，擋內層五類 docs 新增；改既有檔、刪除、移出內層放行。第 4 輪兩點（第二行起行首 # 註解、`$((1<<n))`）已修並有對應測試。hook 執行失敗時擋下（fail-closed）；`pr_policy.diff_entries` 的狀態欄與 `ctx.root` 用法相符；稽核檔讀取端（done-audit.sh 經 `on_main`、swe-redo-start.sh）內外兩層都找；guards.md 對 `PR_AUTO_REASONS` 的更正與 pr_policy.py 一致。checks.md 的「疑似憑證」四處：guards.md 兩處是既有的憑證路徑說明，hooks-test.sh 兩處不在本 diff 改動行內，非外洩。

不阻擋合併的觀察（詞法判斷的殘餘限制，漏擋時有 pre-commit 與 task_guard 補擋）：其一，`_strip_heredocs` 不看引號，且只排除 `<<` 前是數字或右括號的情形，`$((a<<n))` 或引號內的 `<< 字` 仍會被當成 heredoc，其後各行的寫入在 hook 層漏擋；其二，`_targets` 略過 `git -C <目錄>`，相對路徑依 cwd 解析，cwd 在某個 oh-my-moda/ 內而 -C 指向另一個 worktree 時，移到外層的 git mv 可能被誤擋，改用絕對路徑即可避開。
