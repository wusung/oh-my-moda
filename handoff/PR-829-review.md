**Task ID:** PR-829-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #829（分支 `pr/swe-hold`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 43cf411ffd72ad98d136be83af6410c42b5be34c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-829/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-829/PR.diff | 140／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-829/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-829/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-829/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `43cf411ffd72ad98d136be83af6410c42b5be34c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-829-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 43cf411ffd72ad98d136be83af6410c42b5be34c
**Review：** PASS

停放標記的判定與各接點（推進器規則 2、關 tab hook、swe_close、swe-fix-start、verifyfail_route、work_audit）已串接，符合 5 個 commit 宣稱的目的。`held` 關 tab 不加 `--force`、不動 worktree；wt-cleanup.sh 的 dirty 判定含未追蹤檔，未提交改動不會被清掉。本次只做靜態審查，沒有執行任何測試。checks.md 列的 hooks-test.sh:792-793 疑似憑證不在本 PR 的 diff 內。

**備註：**
- scripts/py/swe_facts.py 的 held 判斷位於 `if wt:` 區塊內、prep 分支 return 之後：停放單沒有 worktree（階段 start）或在 `prep/*` 分支時，仍會催 swe。
- held 另要求 `not handed()`，但 `task_held`（swe-fix-start.sh 用）沒有此條件。停放標記寫入後 PR 紀錄又被更新時，現有 tab 會回到 fix／conflict 催辦，修正重派則仍判停放，兩邊不一致。
- work_audit.py 以「該張單」判停放，`task_held` 以「編號最大的派工單」判定：舊單留有標記、新單已無標記時，舊單仍顯示 QUEUED。
- 停放標記只靠約定由 lead 寫入，程式不驗證寫入者；swe 在自己派工單的行首寫入同一行，即可讓 tab 被放行關閉（與「等前置 PR」標記同一信任模型）。
- reference/scripts.md 只更新了 swe_close.py 一列；`swe_facts.py --root R held <TaskID>` 新用法只寫在程式內註解，檔頭用法說明也未列。
- scripts/tests/test_swe_facts_stage_order.py 檔尾多一個空行。
