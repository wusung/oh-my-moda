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

全部 32 個檔案、3 個 diff 部分均已讀完；SA-365-merge-platform.md（驗收單）與 REQ-323（第 2 批，FR-323-32～39、AC-323-34／35）亦已讀完。

判定：PASS。改動與驗收條件相符，未發現可重現的缺陷；CI 測試於同一 head 已顯示 PASS（PR 說明：oh-my-moda-cli sa365_ 21 項、d330_ 27 項；oh-my-moda-config --lib 1269 項；oh-my-moda-model --lib 198 項、sa365_ 42 項；oh-my-moda-agent --lib 1550 項、subagent 52 項），不以「測試可能失敗」作為 FAIL 理由。

主要檢查點：
- `api` 協定選擇：僅認得 `chat-completions`/`responses`，其他值停用供應商且錯誤訊息不帶使用者輸入（settings/provider/parse.rs）；未寫 `api` 時由 `endpoint_host` 判主機，且主機判斷僅集中於 model_access/custom.rs 的 `protocol()`，responses/ 解碼器內無主機或登入邏輯，符合 FR-323-32／39。
- 請求本體：固定 model/stream: true/store: false，input/instructions；不送 previous_response_id/conversation/background/temperature/top_p/stream_options/tool_choice；工具定義同一層 strict: false；reasoning.effort 與 reasoning.summary: "auto"；max_output_tokens。符合 FR-323-33／34。
- 串流解碼：response.output_item.done 以 done 項目為準，response.completed 不再讀 output（避免真實端點帶完整 output 時工具重複登記，修正 0dd8674fa 缺陷）；僅 completed 時 finish() 送工具，incomplete 不送工具並回停止原因；failed/error 報錯而非空白回覆。符合 FR-323-36／37。
- 推理項目：provider_items 原樣保存，依 origin（供應商／模型）判斷是否可重送；換模型／換供應商／壓縮不帶回；stream-json 與 replay_blocks 皆濾掉 provider_items，不洩漏 encrypted_content；Debug 僅印 origin 與 item_count。符合 FR-323-35。
- 用量：input_tokens − cached_tokens − cache_write_tokens，ttl_12h_tokens 歸 1 小時、其餘歸 5 分鐘，output_tokens 已含推理不另計。符合 FR-323-38。
- 文件與相容性：docs/usage.md 與 docs/notes/swe/SA-365.md 已更新；未改 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、衝突標記或憑證。

**備註：**
- 未對真實 OpenAI 端點實測；PR 說明與 REQ-323 實機驗收段均註明 OpenAI／OpenRouter 未實測，不擋合入。
- `client.rs finish()` 將 provider_items 轉 ThinkingBlock 時，轉換失敗靜默略過（`if let Ok`）；資料為自產自用，風險極低。
- docs/usage.md `api` 欄位表格行寫「chat-completions（預設）」，實際預設視主機而定，但同段後文已說明未設 `api` 時由主機決定，兩者不矛盾。

**Head:** 83ec3fb56db39901344550e4e765a5148f81728d
**Review:** PASS
