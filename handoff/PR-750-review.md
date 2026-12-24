**Task ID:** PR-750-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #750（分支 `pr/docs-inner-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e5e798b84e7577819725d49a135f4c89403c4361
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/PR.diff | 518／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e5e798b84e7577819725d49a135f4c89403c4361`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-750-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** e5e798b84e7577819725d49a135f4c89403c4361
**Review：** FAIL
- scripts/py/inner_docs_guard.py｜實作缺陷｜`_clean` 認不出「第二行起、行首的 #」註解：換行時 `c = " ; "` 以三字元字串整個 append 進 out，下一個 `#` 判斷 `out[-1].isspace() or out[-1] in OPS` 時 out[-1] 是 `" ; "`，兩者皆 False，註解不會去掉（只有整段第一行、有縮排或同行空白後的 # 才認得）。後果一（漏擋）：`ls⏎# don't⏎cp /tmp/a.md <內層 notes>/B.md` 的撇號被當成開引號，shlex 拋 ValueError、`_segments` 回 None，只剩重導向比對，cp／mv／touch／mkdir／tee 全部漏擋。後果二（誤擋）：`ls⏎# echo x > <內層 notes>/A.md` 只是註解卻被當成重導向擋下。commit 412f29140 宣稱已修註解解析，`_clean` docstring 也寫「去掉註解（字首的 #，到行尾）」，但最常見的寫法未涵蓋；現有測試的註解都在第一行，所以沒抓到。建議：換行改為 `out.extend(" ; ")`（或判斷用 `out[-1][-1]`），並在 test_bash_comment_and_fd_redirect_denied、test_bash_comment_only_allowed 各補上述一例。

以上由讀碼推得（review tab 沒有 Bash，未實際執行）。其餘核對：pre-commit、task_guard 規則 6、path-typo-guard 的呼叫與 fail-closed 處理、swe-fix／swe-redo 的筆記路徑與 N1 測試、guards.md 的 PR_AUTO_REASONS 說明與 pr_policy.py 一致，未見缺陷；checks.md 的疑似憑證是既有的路徑字樣，不是憑證值。

不擋合併、可一併處理：`RE_HEREDOC` 會把 `$((1<<n))` 與引號內的 `<<EOF` 當成 heredoc，之後各行都不檢查；`staged` 以 REVERT_HEAD 本身查檔，還原「刪除或移出內層檔」的 commit 時檔案只在 REVERT_HEAD 的父 commit，會被當成新增而擋下。兩者都少見，前者另有 pre-commit 把關。
