**Task ID:** PR-858-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-081 的 PR #858（swe 分支 `D-081-swe-20262485`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b3888f12b95c80c67d155e43fb2673f9fb4d195c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-858/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-081 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-081-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-858/PR.diff | 121／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-858/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-858/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b3888f12b95c80c67d155e43fb2673f9fb4d195c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-858-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b3888f12b95c80c67d155e43fb2673f9fb4d195c
**Review：** PASS

判定摘要：D-081（PR #858）全部改動圍繞 FR-081-11「以端點回報為準」與 X1／X1-dur 兩項缺陷修正，未引入與任務無關的改動，未刪除既有行為。

- usage.rs `stats_from_history`：助手回覆有端點 usage 時輸入只採 `u.input_tokens`，pending 估算歸零；無 usage 時才退估算並標示 `estimated`；會話結尾殘留輸入亦估算並標示（符合 AC-081-13/14/15）。
- payload.rs `count_history`：同一邏輯並累加 `total_api_duration_ms`，使 statusLine `cost.total_cost_usd` 與 `/usage` 花費採同一套 token 數（AC-081-17、X1 通過）。
- interrupted.rs `generate_once`：以 `Instant` 計時並寫入 `generation.usage.api_duration_ms`；endpoint 未回報 usage 時建立僅含 duration 的紀錄（X1-dur 通過）。
- traits.rs：`Usage` 新增 `api_duration_ms`（`#[serde(default)]`）並寫入 `to_api_json` / transcript。
- response.rs / sse.rs：解析與合併 `api_duration_ms`。
- 新增單元測試：usage/tests.rs endpoint-input 優先、中斷請求標示 estimated；statusline/tests.rs `count_history` 累加 `api_duration_ms`。
- docs/notes/swe/D-081.md 補 2026-12-26 Redo 筆記，純文件。

未見可重現的正確性缺陷、憑證、衝突標記、scripts／hooks／AGENTS.md 變動、巢狀重複目錄或備份暫存檔；兩核心函式皆 <100 行、檔案皆 <800 行，未超 module_lint 約束（依 diff 規模判斷；build/test/lint 由腳本另判）。

備註：
- interrupted.rs 的 elapsed 同時涵蓋 event-sink 觀察開銷，非純 API 網路耗時，屬計量粒度取捨，非缺陷。
- 若同會話先出現無-usage 再出現有-usage 的助手回覆，session-level `estimated` 旗標會保持 true；此為既有語義，本 PR 未改變，且不影響 per-request token 數。
