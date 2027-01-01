**Task ID:** PR-1167-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-370-pr1 的 PR #1167（swe 分支 `SA-370-pr1-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ad2bde55c903984428dcf00efa3b2bb4685f5aed
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1167/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-370-pr1 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-370-pr1-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1167/PR.diff | 586／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1167/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1167/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ad2bde55c903984428dcf00efa3b2bb4685f5aed`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1167-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ad2bde55c903984428dcf00efa3b2bb4685f5aed
**Review：** PASS

判定摘要：PR #1167（SA-370-pr1，head ad2bde55c）共 11 檔、586 行全為新增，僅新增 `oh-my-moda/crates/oh-my-moda-model/src/chat_completions/anthropic/` 下的 mod.rs／request.rs／events.rs／recover.rs／pages.rs 與各自的 tests.rs，並在 `chat_completions/mod.rs` 加入 `mod anthropic;` 一行；另加 swe 筆記 `docs/notes/swe/SA-370.md`。未碰到「不可碰」清單（client/config/models/protocol.rs、lib.rs、anthropic.rs、thinking.rs、model_access*、oh-my-moda-config、tests/it/*），協定仍不可達，符合 PR 1 範圍。

與 lead 單（SA-370-pr1-lead.md）及 REQ-326（FR-326-05／09／13）對照：`build_request` 僅送 model/max_tokens/messages/stream，有內容才送 system/tools；thinking_blocks 只回送同 origin、非空 signature 的 thinking 與有 data 的 redacted_thinking，且僅索引 ≥ bound_from；`next_after_id` 最多 20 頁、last_id 非空且非重複；回應上限 1024 區塊、thinking 8 MiB，超過送固定文字 error 且不帶回應內容；錯誤型別、壞型別、缺頁／負／超界索引均不 panic；端點 error 事件原樣回傳；串流與整份 JSON 解碼結果一致。單元測試以 sa370_ 前綴置於各檔 tests.rs，且同 head CI 已過：lint／build-test／windows-build（run 53085890124），`oh-my-moda-model --lib` 225 項（run 53188708164）。故判定 PASS，無 FAIL 項目。

備註：
- translate_prompt 僅取字串內容，陣列內容（圖片）會變成空文字；此為已知限制，已寫進 docs/notes/swe/SA-370.md，PR 2 處理，不列為 FAIL。
- 1024 區塊與 8 MiB 為 triage 值，非 REQ 條文，已由 lead 採用；第二批 cb2c4d079 已依 lead 審查改為「整個區塊序列化後長度含未知欄位計入 8 MiB，後續 delta 照加」。
- PR 1 不接線（Protocol／settings 仍拒 anthropic-messages），金鑰、deniedModels、重新導向等安全條件留給 PR 2。
