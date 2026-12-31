**Task ID:** PR-1066-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-098 的 PR #1066（swe 分支 `D-098-swe-20262722`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8bbba9d87a180f523e72a45818fc1a93000f29cd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1066/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-098 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-098-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1066/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1066/PR.part-01.diff | 2174／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1066/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1066/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8bbba9d87a180f523e72a45818fc1a93000f29cd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1066-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8bbba9d87a180f523e72a45818fc1a93000f29cd
**Review：** PASS

判定摘要：PR #1066（D-098-swe-20262722）共 19 個檔案（+2174／-33），全部在 `oh-my-moda/crates/oh-my-moda-mcp` 內，僅實作 MCP 事件訂閱的傳輸層（REQ-261 FR-261-07）：`McpClient::subscribe_event`、伺服器廣告 push 則 `events/stream`（stdio 與 HTTP）、否則 `events/poll`、兩者皆無則停止並說明原因；`Active` 全訂閱僅一次、`Event`/`Gap`/`Error`/`Stopped`，重複 `eventId` 不再送出；斷線後從最後位置以 1、2、4、8、16、30 秒間隔重訂閱，連續 5 次未確認停止；HTTP 超過心跳間隔 3 倍視為斷線；HTTP `-32020` 重新 `events/list` 後再訂閱一次，拒絕或終止不重試；丟棄 `Receiver` 即取消（stdio 送 `notifications/cancelled`，HTTP 關閉連線），訂閱僅持有 `Weak<Connection>`，不阻礙工具呼叫或連線釋放；HTTP `events/poll`/`events/stream` 帶 `Mcp-Name` 與 `Mcp-Param-*`，`events/list` 中 `x-mcp-header` 不合規格的事件不列出。新增 `d098_*` 整合測試與 `state` 單元測試，`param_headers` 測試隨介面改動同步更新。

驗收條件對照：AC-261-01／03／04／02（開關、`McpEvents` 工具、使用者核准、事件可見）明確歸屬第 3 張 PR（本單「還沒有產品程式呼叫它），不在本審查範圍，不列為未達成；本單對應的 NFR-261-01（不影響現有工具呼叫）與 NFR-261-02（`cargo test --workspace` 全綠）均符合，CI 所列本 head 相關結果（d098_ 32 項、lib 74 項、整合 187 項、cli d098_ 5 項）皆 PASS。未發現明顯正確性缺陷、刪除既有行為、與任務無關改動、scripts/hooks 變更、憑證或衝突標記。

備註：
- `subscribe_event` 在連線既非 stdio 亦非 http 的極端邊界下，會回傳一個不會收到內容的 `Receiver`；產品呼叫端在第 3 張 PR 才接入，此時不列為缺陷。
- `poll.rs` 用 `MAX_UNCONFIRMED`＝5 作為輪詢連續失敗上限（名稱語義是「未確認」計數），行為與測試預期的 5 次後停止一致。
- 核准流程提示文字、`bypassPermissions`/`dontAsk`/subagent 拒絕、`/tasks` 停止、訂閱通知送回主對話等，皆屬第 3 張 PR `McpEvents` 工具範圍，不在本單判定。
