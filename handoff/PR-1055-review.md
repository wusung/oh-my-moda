**Task ID:** PR-1055-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-337 的 PR #1055（swe 分支 `D-337-swe-20262714`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8dd9231d6f81bc624e093180d195e6b6c82bb953
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1055/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-337 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-337-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1055/PR.diff | 509／54 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1055/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1055/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8dd9231d6f81bc624e093180d195e6b6c82bb953`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1055-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8dd9231d6f81bc624e093180d195e6b6c82bb953
**Review：** PASS

D-337（PR #1055）：背景命令與背景工作結束時自動通知模型（REQ-191 FR-191-13、AC-191-12～19；通知以 UserPromptSubmit 執行，REQ-309 FR-309-09）。全 diff 已逐段讀完，並與需求文件 REQ-191、REQ-309 及合併單 D-337-merge-platform.md 對照，未發現可重現缺陷。

判定：
- 通知內容與狀態對照 AC-191-12～15 一致：exit 0 → completed (exit code 0)；exit n → failed with exit code n；無碼 → was terminated by a signal；Stopped → killed + StopReason::message；`<task-notification>` 與 task-id／output-file／status／summary 欄位齊全（oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/tasks/notice.rs）。
- 取出與標記 notified 在同一鎖內完成，每個命令只通知一次，之後請求透過會話紀錄仍看得到且不重複（AC-191-17）。
- 子代理僅取自己的啟動者通知；Leave／SubagentEnd 停止不通知；使用者 /tasks 停止不喚醒閒置會話，附在下一則請求（AC-191-16、AC-191-18）。
- /clear（session_switch.rs detach_main）之後的舊對話命令只顯示摘要，不送模型；描述中的 & < > @ 已跳脫（AC-191-19）。
- 閒置喚醒自動送出一則回合，輸入列文字保留，執行 UserPromptSubmit hook（Origin::Background，FR-309-09）；四處互動等待迴圈（bar_input、auto_recap、usage_view、background_review）已改用 ready／pending。
- CI 已在 head d429ba157 綠燈：d337_ 8 項、agent --lib 1468 項、sa191_ agent 25 項、d088_ 3、d124_ 16、cli sa191_ 11、d317_ 2、sa336_ 33＋1略過、sa354_ 14；前一個 commit 的 1 項失敗已由 d429ba157 改為檢查原始輸出，產品碼未變，不列為 FAIL 理由（同一 head CI 已 PASS，不得以「測試會失敗」列 FAIL）。
- 未見與任務無關的改動、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份／暫存檔、無巢狀重複目錄、無 crates/ 外可編譯 .rs、無憑證、無衝突標記（與 checks.md、files.txt 一致）。

**備註：**
- 使用者以 /tasks 停止的命令，結束後不會在畫面印出摘要行（wakes_main 回 false 使 deliver_commands 提前返回；該條仍隨下一請求送給模型）。規範只要求不喚醒、下一請求附通知，未強制畫面摘要，屬設計取捨，PASS 不受影響。
