**Task ID:** PR-1105-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-346 的 PR #1105（swe 分支 `SA-346-swe-20262777`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0bef150b2ce8aa049253a01168e594ec8ff0b811
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1105/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1105/PR.diff | 969／27 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1105/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1105/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0bef150b2ce8aa049253a01168e594ec8ff0b811`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1105-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0bef150b2ce8aa049253a01168e594ec8ff0b811
**Review：** PASS

SA-346（本批唯一任務，PR #1105，head 0bef150b2ce8aa049253a01168e594ec8ff0b811）：判定 PASS。新增 SessionStart hook（批次 4 第 1 段；REQ-309 FR-309-17），實作與測試皆符合合併單宣告範圍，無可重現缺陷，亦未刪除既有行為：

觸發與 source：startup（新會話）、resume（`-c`／恢復）、clear（`/clear`）、fork（分出）皆正確比對，matcher 依 source 篩選（hooks session_start/tests matcher_matches_source；cli sa346_session_start matcher_selects_the_source）。
內容送達：純文字與 additionalContext（exit 0／1）置於第一則使用者訊息之前（content_comes_before_the_message；the_first_message_waits_for_the_hook）；`-p` 多輪訊息只執行一次且內容出現在每個請求（several_messages_run_the_hook_once）；恢復會話僅送最後一次內容，舊內容不重複（keep_latest；only_the_latest_content_is_sent）。
不擋下會話：exit 2、block（decision）、continue: false、逾時皆讓會話照常進行，原因不送給模型，`-p` 不顯示失敗（the_session_cannot_be_refused；a_timed_out_hook_adds_nothing；print_notice 對 Notice::Failure 不回傳事件）；systemMessage 仍送出，decision／continue 不作用（block_and_continue_have_no_effect）。
互動模式：背景執行不阻塞畫面，第一則訊息等待完成才送出，Esc 終止 hook 並將訊息放回輸入列（runs_without_waiting_for_a_message；the_first_message_waits_for_the_hook；esc_stops_the_hook_and_returns_the_message；the_reason_of_a_failed_hook_is_shown）；失敗原因顯示於畫面但不進模型請求。
限制與守門：只接受 command hook，HTTP 與其他類型警告後不執行（http_hooks_are_not_supported）；--bare／--safe-mode 使用者 hook 不執行、managed 照常（restricted_modes_run_only_managed_hooks）；不送心跳（FR-309-21）；每個 hook 內容上限 10,000 字元經 stop_hook::shorten（record）。
既有測試同步調整：d177_hook_layers、d201_hook_events、sa348_validate_hooks 及 agent hooks 的 check／load／tests 將 SessionStart 事件改為 SessionEnd（現已受支援）；無重複巢狀目錄、備份暫存檔、衝突標記；scripts／hooks／.claude／.github／AGENTS.md 未被修改（crates 內 hooks tests.rs 為單元測試檔，非 .claude/hooks）；docs/usage.md 同步補充事件表與 SessionStart 說明。

CI：以 merge 單記載之 head 0bef150b2ce8aa049253a01168e594ec8ff0b811 run 結果為準，皆通過（oh-my-moda-hooks --lib 238，run 52968298980；oh-my-moda-config --lib 1299，run 52970002104；oh-my-moda-agent --lib 1658，run 52968758280；oh-my-moda-cli sa346_ 130，run 52969002662；d124_ 16，run 52969374825；d201_ 9，run 52969672874）。本環境未開放 Bash，無法在本地重跑測試。

**備註：**
- 本段為批次 4 第 1 段；SessionEnd、compact 來源（source 為 compact）、sessionTitle、initialUserMessage（僅 -p）、watchPaths、reloadSkills、CLAUDE_ENV_FILE 均已在 PR 說明與 docs/usage.md 標註「還沒做／尚未支援」，非本段驗收範圍，不列為缺陷。
- AC-309-16「互動模式未信任資料夾時不執行任何 hook」由 REQ-293 資料夾信任機制把關，不在本 diff 的會話切換路徑內，本單不判定。
- docs/usage.md:4765 private-key 偵測為既存內容，本 diff 未碰觸，不列為問題。
