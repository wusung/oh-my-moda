**Task ID:** PR-1078-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-365 的 PR #1078（swe 分支 `SA-365-swe-20262738`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 83ec3fb56db39901344550e4e765a5148f81728d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1078/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-365 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1078/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1078/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1078/PR.part-02.diff | 3270／39 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1078/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1078/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `83ec3fb56db39901344550e4e765a5148f81728d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1078-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 83ec3fb56db39901344550e4e765a5148f81728d
**Review：** PASS

SA-365（PR #1078）：已全部讀完 checks.md、files.txt 與三份 diff 分段，並核對 REQ-323 第 2 批（FR-323-32～39、AC-323-34／35）。改動僅限本任務：新增 `chat_completions/protocol.rs` 協定介面與 `chat_completions/responses/`（mod.rs/request.rs/events.rs + 測試）；設定 `api` 欄位僅認 `chat-completions`/`responses`，其餘值停用供應商且錯誤訊息不印使用者輸入；未寫 `api` 時以主機決定，且 `api.openai.com` 主機判斷只在 `model_access/custom.rs`（FR-323-39）；請求固定 `store: false`/`stream: true`，不送 `previous_response_id`/`conversation`/`background`/`temperature`/`top_p`/`stream_options`/`tool_choice`；工具定義同一層 `strict: false`；推理摘要僅於 `reasoning.supported` 且使用者開啟 thinking 時送 `summary: "auto"`；推理項目僅回傳產生它的同一供應商／同一模型，並經 origin 與 bytes 邊界完整性檢查，換模型／換供應商／壓縮後不攜帶；`response.completed` 不再讀 `output`，避免工具重複登記；`finish()` 僅於 `completed` 時送工具，`incomplete` 不送且 stop_reason 為 `max_tokens`；`provider_items`/`encrypted_content` 於 stream-json 與輸出遭過濾，Debug 不印項目內容；用量按 `input_tokens − cached − cache_write`，快取寫入拆 12 小時／其餘。驗收條件以 CLI 與 model 整合測試覆蓋（續接舊推理、換模型不帶推理、壓縮後捨棄、輸出不洩漏、stream-json 與 Chat Completions 對齊、completed 帶完整 output 不重複工具、第一個工具空參數不外洩），與 PR 說明引用之 CI run 相符（sa365_ 21/42 項、d330_ 27 項、config --lib 1269 項、model --lib 198 項、agent --lib 1550 項、subagent 52 項）。未見明顯正確性缺陷、刪除既有行為、與任務無關的改動、碰觸 scripts/hooks、備份暫存檔、巢狀重複目錄、crates/ 外的 .rs、或憑證。

**備註：**
- 預設行為變更：`baseURL` 為 `api.openai.com` 且未寫 `api` 的供應商，從 Chat Completions 改為 Responses；PR 說明「升級影響」與 docs/usage.md 已寫明，維持舊行為請設 `"api": "chat-completions"`，不列為缺陷。
- 測試以本機 stub 與 OpenAI 官方範例事件回放（`tests/fixtures/sa365/`），未對真實 OpenAI 端點實測，PR 說明已註明。
- `reasoning.effort` 規則於本 REQ 保留但不實作（實作移至 SA-179，REQ-323 變更紀錄 2026-12-31），本 PR 僅保留參數傳遞，不列為缺陷。
- 判定以 PR head `83ec3fb56db39901344550e4e765a5148f81728d` 所引 CI 結果為綠燈；本 tab 僅審查，不自行編譯或測試。
