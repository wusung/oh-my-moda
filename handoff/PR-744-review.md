**Task ID:** PR-744-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-214 的 PR #744（swe 分支 `D-214-swe-20262355`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8fbf647e147606b3a725460b176c255af2b126c8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-744/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-214 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-214-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-744/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-744/PR.part-01.diff | 1456／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-744/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-744/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8fbf647e147606b3a725460b176c255af2b126c8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-744-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8fbf647e147606b3a725460b176c255af2b126c8
**Review：** PASS

摘要：已讀完兩份 diff，並對照 REQ-315 FR-315-07、AC-315-10～12 與 worktree 內的呼叫端。本次只做靜態審查，沒有執行測試；測試結果以 CI 為準。

即時顯示：文字由約每 50～100 ms 一次的 tick() 寫出，沒有換行的長段落顯示在暫時區，符合 1 秒上限。確定的列與一次印出共用同一個 MarkdownStream，回覆與已收到的原文相符才略過重印。模型層累積的文字與送給 UI 的 text_delta 是同一份，不會因比對不符而重複印出；端點回 JSON（不串流）時照舊在收完後印出。

中斷與錯誤：Esc、Ctrl+C 經 settle() 在中斷列之前寫出已收到的文字；斷線與替代模型重新請求經 End(None) 收尾，新的回覆另起一則。回合上限的收尾文字以 Muted 略過即時顯示，離開時自動還原。

底部區：暫時區在捲動區域之外，高度有上限；核准詢問前先清掉。鎖的順序固定為底部區再到即時回覆，push() 只讀 atomic，沒有發現死結路徑。終端縮到太小時，已確定的列仍會寫出。

範圍：-p 與子代理的 render_tool_events 為否，不受影響。sa210_turn_status.rs 只改完成列的比對方式，沒有放寬秒數的判斷。crates 外只有任務筆記與 docs/usage.md，與任務相關；沒有改 scripts／hooks，沒有備份檔或憑證。

不影響判定的備註：使用替代模型的 stderr 通知改在回覆之後出現，PR 說明已列為已知限制，REQ-315 沒有規定其順序。
