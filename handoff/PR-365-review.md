**Task ID:** PR-365-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-110 的 PR #365（swe 分支 `SA-110-swe-20261789`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d857025aa709e9e69418c4225556a55422f90080
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-110 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-110-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/PR.diff | 723／70 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-365/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d857025aa709e9e69418c4225556a55422f90080`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-365-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d857025aa709e9e69418c4225556a55422f90080
**Review：** PASS

審查摘要：PR #365（SA-110，head d857025aa）實作 REQ-091 `/goal` 自動回合迴圈：以 interactive/goal_loop.rs 驅動，每回合結束以「條件＋完整對話」（history_recorder snapshot）送小模型評估器（evaluator::evaluator_model，OMMD_DEFAULT_HAIKU_MODEL 可覆寫，輸入＋輸出 token 別計量），Not yet met 自動續行並帶回評估理由、Met/Impossible 結束並保存 outcome 紀錄；背景子作業執行中跳過評估，依 CLAUDE_CODE_GOAL_CHECKIN_MINUTES 發 check-in（30m→1h→2h→2h，主動上限 3 次，0 同時停用 check-in 與自動重試）；連續 3 回合無 tool use 印卡死警告並停止迴圈，goal 保留；錯誤分類為不可恢復（清除目標並印「Goal cleared after an unrecoverable error」固定訊息、不誤判為 Impossible）、暫停（rate limit/hook 終結）與自動重試上限 3 次後暫停；disableAllHooks（任一層）與 managed settings 的 allowManagedHooksOnly 時 `/goal` 不可用且不送評估請求；`/goal clear` 別名與 `/clear` 連帶清除；底部狀態列僅於 active 時顯示；set_goal 區分 Empty 與 TooLong（4,000 字元），新設定取代舊設定並提示。新增 goal/{checkin,errors,evaluator,stall} 純函式子模組及各自單元測試，interactive.rs 評估區塊已拆出，單檔行數回落至 800 行上限以下；僅增 docs/notes/swe/SA-110.md 修正筆記，無 scripts／hooks、憑證、巢狀重複目錄、備份暫存檔，與 main 合併乾淨。前輪三項回退缺陷（FR-091-01 set_goal 長度誤判為 Empty、FR-091-02 評估僅傳本輪輸入、interactive.rs 單檔超 800 行 lint）均已對應修正，符合 AC-091-01…AC-091-09，判定 PASS，可合入 main。
