# 待派派工單複核（triage）

- **From**：lead　**To**：triage（`wD:pF8`）

swe 名額空出後會依序派下列派工單。它們寫成後，main 與已審過的分支改了不少，請先複核，避免 swe 照過期內容做。

對象（皆在 `/home/ubuntu/Workspace/oh-my-moda/handoff/`）：D-408-lead.md、D-412-lead.md、SA-139-pr1-lead.md、SA-304-b1 的派工單、SA-199-pr1 的派工單、SA-186-pr1 的派工單、D-341、D-353／D-345 的派工單。SA-170 另以 REQ-170 的實測為準核對。

每張檢查三件事：

1. 任務是否已在 main，或已由其他已審過的分支完成。
2. 單內的檔案、函式、行號是否仍存在；已審過待合入的分支（D-405、D-409、D-411、D-413、D-418、D-419、D-420、SA-420 PR 1、D-375、SA-384、SA-415、SA-416）是否改到同一處。
3. 指定的測試名稱是否存在；修正後哪些既有測試的前提會過期。D-366 就因此被 CI 擋下：`d263_` 的對照組依賴被修掉的行為。

結果每張一行寫在下方：可派、要改（列出改什麼）、不必派。只讀碼，不改派工單、不改產品。

## Reply

### 第一批（main `f24abf71f`；只讀碼，未跑測試）

- **D-408：要改。** 缺陷仍在 main，函式與位置有效；與 SA-415、D-413 未改到同一處。補三點：① `agent/tests/it/subagent_tools_test.rs:167-180` `test_send_and_receive_messages` 斷言 tool 送訊成功，修後必敗，先列入清單（同檔 241-299 與 `subagent/active/tests.rs:23` 直接呼叫 `send_message` 本體，本體不改就不受影響）② 第三個入口 `cli/src/commands/subagent/send.rs` 也印 `Message sent`，單內只列兩個；新行程能否查到 id 未查，請 swe 確認，查得到就同樣改 ③ `agent.rs` 800／800 不得增行。
- **D-412：要改。** 缺陷位置仍在，已審分支與 D-410 未改到。① **規格漏讀取端**：`cli/src/commands/autocompact.rs:137-160` `effective_window` 只讀單一可寫設定檔（`run` 用 `writable_settings_path()`），`/autocompact` 顯示值因此看不到 managed；須納入改點，順序為環境變數 > managed > 該設定檔 ② D-414（進行中，分支尚無產品改動）會讓 managed 讀取端改讀快照：後合入的一方要改；D-414 先合時 `read_candidates()` 不得再直接讀磁碟。
- **SA-139-pr1：可派。** `mcp/src/modern.rs:62-68` 與 main 相同；呼叫端 `connection.rs:171`、`http.rs:241`、`transport.rs:138`。SA-420 PR 1、D-419、SA-416 改到後三檔或 `client.rs`，未改 `check_result_type`；行號合入後會移動。既有測試只見 `input_required` 與 `complete`，前提不受影響。提醒：`check_result_type` 對所有方法生效，改後 `tools/list` 等回未知值也會報錯，符合單內「其他未知值走同一錯誤」。
