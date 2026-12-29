**Task ID:** PR-990-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-347 的 PR #990（swe 分支 `SA-347-swe-20262633`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b7539dab1275c24fe345a14df3c6bbf01f4a6d42
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-990/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-347 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-990/PR.diff | 180／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-990/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-990/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b7539dab1275c24fe345a14df3c6bbf01f4a6d42`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-990-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b7539dab1275c24fe345a14df3c6bbf01f4a6d42
**Review：** PASS

SA-347（PR #990，head b7539dab1275c24fe345a14df3c6bbf01f4a6d42）：REQ-310 批次 4b「Ctrl+O 查看壓縮摘要全文」，對應 AC-310-16。實作在 `oh-my-moda/crates/oh-my-moda-cli/src/interactive/compact_summary.rs` 新增 `done_line()` 與 `requested()`：僅在固定底部區閒置時生效，且整批位元組只能是 Ctrl+O 才會處理，從 `agent.history_recorder.compaction_state().summary` 取最近一次摘要，印出前以 `strip_terminal_controls` 移除終端控制字元；`bar_input::read` 將 Ctrl+O 內容以 `bottom_bar::note` 顯示後繼續等待，輸入列草稿保留；`compact_command.rs` 壓縮完成時印出 `done_line()`（底部區為 `Compacted (ctrl+o to see full summary)`，否則為 `Compacted`）；`interactive.rs` 將 `&agent` 傳入 `read_stdin_units`/`bar_input::read`，兩者唯一呼叫點已同步。文件同步更新：docs/usage.md 增加查看摘要說明，docs/notes/swe/SA-347.md 追加 swe 筆記。新增測試 sa347_compact_summary（3 測：尚未壓縮不作用、自動壓縮後／接續會話可看摘要、Ctrl+O 夾在其他輸入內不作用），sa347_overflow_interactive::Stub 增設 `summary` 欄位（derive Default，建構子以 `..Self::default()`，既有測試相容）。
靜態核對結果：`read_stdin_units` 與 `bar_input::read` 僅在 interactive.rs 呼叫，呼叫點與簽名已同步；`bottom_bar::note`、`Agent.history_recorder`、`HistoryRecorder::compaction_state()`、`CompactionState.summary`、`strip_terminal_controls` 均為 pub 並可解析；無 crates/ 外的 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證；未刪除既有行為、未夾帶與任務無關的改動。未發現可重現的正確性缺陷、未達成的驗收條件、或安全／資料遺失問題；故不列任何 FAIL 條目。
