**Task ID:** PR-752-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-235 的 PR #752（swe 分支 `D-235-swe-20262357`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9fc94a522f4815997b60d13a02fae3979bb71294
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-752/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-235 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-235-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-752/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-752/PR.part-01.diff | 1701／474 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-752/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-752/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9fc94a522f4815997b60d13a02fae3979bb71294`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-752-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9fc94a522f4815997b60d13a02fae3979bb71294
**Review：** PASS

摘要：兩份 diff 全部讀完，對照 REQ-189 FR-189-16～20、AC-189-13～23 與 PM 對 OQ-5～8 的裁決，沒有發現實作缺陷。以下都是讀碼結論；沒有執行測試，測試數字以 swe 的 Reply 與 CI 為準。

狀態由行程持有，檔名由 `Uuid` 產生，只在 `attach_history` 綁定會話時讀檔；符號連結、非目前使用者擁有、格式錯誤與相對路徑都視為沒有狀態。寫入隔離先看目前目錄，再看通過 `state::verify` 的狀態，因此狀態只能增加限制。`ExitWorktree` 先在主工作樹執行移除，成功後才切換目錄；驗證不過時不切換、不移除、不刪除狀態。寫入目標改用 `resolve_path` 展開懸空連結，循環或沒有權限時拒絕。`path` 必須與登記的 linked worktree 完全相同，而且先於外部核准檢查。既有測試期待值的修改都有條文依據，沒有與任務無關的改動。

不擋合入的文件問題（可另行修正）：docs/usage.md 新增「Bash 只檢查命令中第一個絕對路徑或以 `~` 開頭的路徑」，但 `tool_main_path` 取出 `~/...` 後沒有展開 HOME，`location::destination` 會把它接在目前目錄之後，判定為在目前 worktree 內。因此在 worktree 根目錄或其下執行 `echo x > ~/<其他 worktree>/f` 不會被這項隔離擋下。這是修正前就有的行為，本 PR 沒有放寬；FR-189-19 對 Bash 只要求現行會檢查的路徑。建議由 PM 決定登錄修正，或更正文件敘述。此項為讀碼推論，未實測。

互動模式的 `/resume`、`/clear` 沒有端對端測試，lead 已安排 qa 在 rc 驗收時補測。
