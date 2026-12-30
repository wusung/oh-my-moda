**Task ID:** PR-1021-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-335 的 PR #1021（swe 分支 `SA-335-swe-20262674`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6ee78d52f410a27910bf7b7d07d7e4b9031ecd92
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1021/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-335 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-335-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1021/PR.diff | 692／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1021/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1021/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6ee78d52f410a27910bf7b7d07d7e4b9031ecd92`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1021-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6ee78d52f410a27910bf7b7d07d7e4b9031ecd92
**Review：** PASS

任務 SA-335（PR #1021，head 6ee78d52f…ecd92）：恢復會話時在畫面重播先前的對話。24 個檔案，+692/−14，改動僅落在 docs 與 oh-my-moda/crates 下的 Rust 原始檔與測試；無 scripts／hooks／.claude/.github/AGENTS.md 變更，無備份暫存檔、巢狀重複目錄、衝突標記或憑證。

對 REQ-010（FR-010-15～23、AC-010-13～21）的核對：AC-010-13，`--resume`、`--continue`、`--session-id`、`--resume --fork-session` 與 `/resume` 四種路徑皆在輸入前重播使用者訊息、助手文字與工具標頭／結果；12 行結果印前 3 行＋`… +9 lines`；與同段對話的進行中畫面僅差耗時列，底部固定區仍可輸入。AC-010-14，LIMIT=200；600 輪純文字顯示 501～600 輪且不含 500；300 輪各含一次工具呼叫（每輪 4 筆）顯示 251～300 且不含 250。AC-010-15，範圍開頭的孤立工具結果不顯示；含壓縮點的會話從最後一個壓縮點開始，印一行 `Conversation compacted · <路徑>`，較早文字不出現。AC-010-16，工具錯誤樣式僅依紀錄的 `is_error` 標記顯示，無結果則顯示 `Interrupted`，不從內容或結束碼猜測；讀入時補上的結果（`repair::is_filled`）當作沒有結果。AC-010-17，重播唯讀 `history_recorder` 的記憶體快照，不送模型請求、不執行工具、不觸發 PreToolUse／PostToolUse／UserPromptSubmit，不寫逐字稿。AC-010-18，使用者訊息（echo_queued）、助手文字（for_stdout）、工具結果（result_rows／clean_line）與標頭（visible_inline）皆經終端控制字元清理。AC-010-19，`/resume` 選定會話後先 `CLEAR_SCREEN` 再重播；取消或 `session not found` 時畫面與會話不變。AC-010-20，`-p` 與 stdin/stdout 非終端時 `enabled()` 偽，不重播；非互動路徑不進入 interactive_loop。AC-010-21，無法解析的逐字稿行略過，其餘照常顯示，不中止啟動；空逐字稿不印任何內容。

實作：`history/replay.rs`（items／first_shown／results_after，決定顯示內容但不印出）、`tool_render/replay.rs`（replay_assistant_text／replay_tool_call，複用 header_line 與 result_rows）、`interactive/replay.rs`（show，依序印出，僅 stdin＋stdout 皆為終端時才動作）；內容取自已載入記憶體，不重新讀檔、不寫檔。lib.rs、loop_、user_messages、skill、messages、tool_render、header、marker、result 做最小的可編譯串接改動（export、pub(crate) 可視性、print_header 拆成 header_line＋print_finished）。測試：新增 `history/replay/tests.rs` 五個單元測試（200 筆範圍、配對結果、補上的結果、壓縮點、系統代送的文字）；新增 `tests/it/sa335_replay_history.rs` 七個端到端測試，對應 AC-010-13～21；`d217_support/screen.rs` 補 ESC D；`sa201_paste_collapse` 與 `sa347_compact_interactive` 的等待條件因重播內容先出現而調整。合併單自述 CI：agent --lib tool_render／history／skill 在 382470b0d 通過；6ee78d52f cli 全套 2854 項與 sa335_ 兩次通過。本審查未自行重新編譯或執行測試（受「只審查、只讀」約束，CI 判定由合併單與 pipeline 負責）。

**備註：**
- 合併單標註行為變更需列入 v0.12.0 changelog，但本 diff 未變更任何 CHANGELOG 檔；建議合併前補齊，屬文件小錯，不列為 FAIL。
- docs/usage.md 將 `--from-pr` 列為會重播先前對話的恢復路徑，實際 `--from-pr` 走非互動 `--print` 路徑不重播；說明與行為略有出入，不列為 FAIL。
- 未達成驗收條件或可重現缺陷：無。
