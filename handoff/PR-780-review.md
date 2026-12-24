**Task ID:** PR-780-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-250 的 PR #780（swe 分支 `D-250-swe-20262384`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** acaf21c483a8b8ce92e20ee3f2f2837ba4dcd54f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-250 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-250-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/PR.diff | 479／31 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-780/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `acaf21c483a8b8ce92e20ee3f2f2837ba4dcd54f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-780-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** acaf21c483a8b8ce92e20ee3f2f2837ba4dcd54f
**Review：** PASS

以靜態閱讀審查完整 diff、head 的相關原始碼與 REQ-189；沒有執行測試，測試結果以 CI 為準。

符合 FR-189-22、23 與 AC-189-26、27：進入的會話以 Write、Edit 寫入主工作樹、git 目錄與其他 linked worktree 時，在權限閘門的規則與模式放行之前就拒絕，核准之後、執行之前再驗一次。狀態驗證不過時拒絕寫入目前 worktree 以外的位置。自行在 worktree 內啟動的會話仍可寫入主工作樹（D-034）。訊息寫出目前的 worktree 與對應的檔案。

Bash 不套用主工作樹的限制，沒有 hook 決策時的檢查時機不變；第 2 批（FR-189-24、25）未做，PR 已寫明。bare、submodule 與 `--separate-git-dir` 都有處理與測試；`--separate-git-dir` 從另一個 linked worktree 進入時只保護 git 目錄，已寫入 docs/usage.md 的已知限制。

解衝突後的 docs/usage.md 沒有殘留衝突標記，D-250 與 D-275 的說明一致。crates/ 以外只有 docs/usage.md 與 swe 筆記，都屬本任務；沒有無關改動、備份檔或憑證。

不影響判定的觀察：自行在 worktree 內啟動的會話，寫入其他 linked worktree 時也改為在詢問之前拒絕，最終結果與以前相同。
