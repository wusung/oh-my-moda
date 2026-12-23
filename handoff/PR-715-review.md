**Task ID:** PR-715-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-198 的 PR #715（swe 分支 `D-198-swe-20262320`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 20e9aad5afff926570cf5717ee52e7bf58677981
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-715/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-198 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-198-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-715/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-715/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-715/PR.part-02.diff | 2096／189 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-715/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-715/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `20e9aad5afff926570cf5717ee52e7bf58677981`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-715-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 20e9aad5afff926570cf5717ee52e7bf58677981
**Review：** PASS

摘要：三份 diff 全部讀完，並對照 REQ-308 第一部分（FR-308-01～09、AC-308-01～10）與任務 worktree 內的相關原始碼。本次為靜態審查，沒有執行測試；測試結果以 CI 與 PR 說明為準。

核對結果：排入、顯示、取回、中斷、貼上、上限與逐行後備都有對應實作與測試。核准詢問開始時會先等監看週期結束，再把草稿移到保留區；排隊項目存在獨立佇列，兩者都不會成為答案。鎖的順序（stdin → BAR → QUEUE）在讀過的路徑中一致，沒有看到死結。多則訊息在 Anthropic 與 OpenAI 相容格式都是同一則 user 訊息的獨立文字區塊，會話紀錄各存一筆。`history_injection.rs` 為原段落搬移，邏輯相同。crates/ 外的四個檔案都與任務相關；沒有 scripts／hooks 改動、備份檔或憑證。

不擋合併的觀察：其一，同一監看週期內一次讀到的多行（沒有貼上標記）會合成一則，結尾未按 Enter 的字也會併入；這與閒置時的既有規則相同，usage.md 的排隊一節沒有寫明。其二，goal 評估期間才排入訊息、且評估結果為續行時，會再印一次完成列，只影響顯示。

合併時機：合併單註明「暫緩合併」，須等 D-198-ommd-screen 的判讀腳本合入 main，並由 lead 移除該行；本 PASS 只針對程式內容，不解除該條件。
