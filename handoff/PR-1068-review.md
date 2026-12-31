**Task ID:** PR-1068-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-087 的 PR #1068（swe 分支 `D-087-swe-20262739`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 30f82bfeba272f605a83d8a1a01401e8427d24cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1068/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-087 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-087-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1068/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1068/PR.part-01.diff | 1080／139 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1068/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1068/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `30f82bfeba272f605a83d8a1a01401e8427d24cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1068-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head:** 30f82bfeba272f605a83d8a1a01401e8427d24cf
**Review:** PASS

摘要：D-087（PR #1068，head 30f82bfeb，swe 分支 D-087-swe-20262739）實作 MCP WebSocket（ws）傳輸，全部符合合併單驗收條件與 REQ-066（PM 重裁 A，2026-12-20；已寫入 FR-066-04／AC-066-04）：`add-json` 與 `.mcp.json`／`--mcp-config` 接受 `"type":"ws"` 並寫入設定（transport 為 ws），拒絕 `"websocket"` 並回 `unknown "type"`，訊息含伺服器名稱且不寫入設定檔；`mcp add --transport` 維持 stdio／sse／http，不接受 ws（`ommd mcp add` 繼續拒絕 WebSocket，與 Claude Code 相同）；連線、升級、`initialize` 合計受 `MCP_TIMEOUT` 限制；headers 在建立連線時送出；錯誤經 `Sanitizer` 遮蔽，401／403 回 `McpServerError::Unauthorized`；斷線後不自動重連，進行中的呼叫立即失敗並標示結果不明，之後的呼叫回報連線已關閉；`reader.rs` 的 `handle_frame` 由 stdio 與 WebSocket 共用，stdio 行為不變。位置（`ws.rs`、`ws/upgrade.rs`）、新增依賴（tokio-tungstenite 僅開 handshake、futures-util）與既有測試改動（d053 ws 改接受、d207 未知型別例改 carrier）與說明一致。

CI（head 30f82bfeb）：oh-my-moda-mcp d087_ 11 項、d098_ 32 項、--lib 74 項；oh-my-moda-cli d087_ 2 項、d053_ 13 項、d207_ 8 項；oh-my-moda-config --lib 1264 項全部通過；mcp/agent/cli 編譯（含測試）與 module_lint 通過。自動檢查確認無巢狀重複目錄、備份／暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動、資源類路徑或憑證。

**備註：**
- cli Cargo.toml 將 tokio-tungstenite 加入 `[dependencies]` 而非 `[dev-dependencies]`，雖然僅供 `tests/it` 整合測試使用；僅影響二進位體積，不影響正確性，不阻合。
- `ws.rs` `request()` 在連線背景工作結束與 waiters 插入的極小競爭竅期內，會等到請求逾時才回報連線已關閉；上限由請求逾時限制，已由斷線與單次呼叫逾時測試覆蓋，不阻合。
