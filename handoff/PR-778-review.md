**Task ID:** PR-778-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #778（分支 `pr/park-scan-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 86a65fe0af8f3e29d1525978c950a6bcecdacebe
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/PR.diff | 126／26 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `86a65fe0af8f3e29d1525978c950a6bcecdacebe`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 86a65fe0af8f3e29d1525978c950a6bcecdacebe
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜第 23 行生命週期段仍只寫「前置 PR 仍 OPEN、worktree 乾淨…時推進器不催開 PR、關 tab」；本 PR 讓 CLOSED（未合入）同樣停放並由推進器關 tab（park_wait.py evaluate 的 CLOSE 分支、automation.md 規則 2 已改），roles.md 未同步，lead 依此文件會誤判 CLOSED 時 tab 不會關。

核對結果：park_wait.py 的 CLOSED 停放分支、pr_opened 的 Head 祖先判定與 archive/「已合入」規則、scan 的 CLOSED 通知（tab 已關才發、tab list 無法解析不發）與 scripts/tests/test_park_wait.py 新增案例一致；SF.HEAD_RE 限定 40 位小寫 hex，傳入 git merge-base 無參數注入風險；automation.md、scripts.md 與程式碼語意一致；diff 內無憑證、無備份檔、無繞過 hooks／git-guard／merge-guard／權限的改動。未執行測試（本單唯讀）。修正方式：roles.md 第 23 行把「前置 PR 仍 OPEN」改為「OPEN 或 CLOSED（未合入）」並補上 CLOSED 時推進器關 tab、裁決由 scan 通知 lead 的敘述，重推後再審。
