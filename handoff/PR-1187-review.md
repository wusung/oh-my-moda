**Task ID:** PR-1187-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-353 的 PR #1187（swe 分支 `D-353-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 81798a2cf88d0efb248395b36cd950ff37ff768c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-353 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-353-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/PR.diff | 237／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `81798a2cf88d0efb248395b36cd950ff37ff768c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1187-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 81798a2cf88d0efb248395b36cd950ff37ff768c
**Review：** PASS

判定依據：
- D-353：`hook/stop.rs` `failed()` 以前以 `format_hook_failure()`（內容已含 stderr）再追加一次 `non_empty(stderr)`，造成 hook stderr 印兩次（stop.rs:130-134 舊版）。`format_hook_failure` 在 hook.rs:372-378 已把 stderr 編進 detail（`hook failed with exit code {c}: {detail}`），修正後只輸出摘要一次（stop.rs:130-133 新版：`format!("({})", format_hook_failure(code, &stderr))`）。新增測試 d353_stop_warning_once.rs（CLI：stderr 中 "D353-MARK" 計數為 1，`out.status.code() == 0`，`stub.received() == 1`）與 hooks 單元測試 d353_failure_text_appears_once（Failed 與 TimedOut 的 mark 各出現 1 次）。CI run 53084436391 d353_：1 項通過。
- D-345：`--bare` 分支改由 `agent/system_prompt_bare.rs` 的 `parts()` 產生（agent.rs:572 委派）：identity 取 `replacement_prompt()`，所選代理時以其內文取代預設身分句，無代理時用原句；保留 CWD、Date、`--append-system-prompt`；工具限制仍由 `tool_filter::apply` 處理，與 `--bare` 無關，無 `--agent` 時行為不變。`replacement_prompt` 為 `pub(super)` 定義於 session_prompt.rs:6，可在子模組 `system_prompt_bare` 呼叫；`system_prompt_append` 為 pub 欄位（agent.rs:49），可安全存取。新增測試 d345_bare_agent.rs（`--agent reviewer`：code 0，system 含代理內文，tools 為 ["read"]；`--agent nosuch`：code 1，未送請求）。CI run 53084765285 d345_：2 項通過。
- 測試註冊：tests/it/main.rs 已加入 `mod d345_bare_agent;` 與 `mod d353_stop_warning_once;`，並依 TESTLIST 慣例補 `// d345` / `// d353` 分隔註解（同時也消除了先前 CI lint 對 d420/sa415 未註冊 mod 的 FAIL；commit 70be9a0926）。
- 文件：docs/usage.md 補註 v0.12.0 `--bare` + `--agent` 行為（2 行）；新增 docs/notes/swe/D-353.md 記錄兩項修正，以及先前 head 34815ef724 與 main 合併衝突、CI lint 53071861492 FAIL 的根因與教訓。
- checks.md 自動項目：無巢狀重複目錄、無備份/暫存檔、無衝突標記、未碰 scripts／hooks／.claude／.github／AGENTS.md、無資源/策略路徑（故不走使用者 GitHub 合併路徑）。docs/usage.md:4869 的 "private-key" 憑證疑慮為預存在、本 diff 未觸碰（改動約在第 241 行附近），非本 PR 引入，僅備註。

CI（同一 head 81798a2cf，PR 說明）：oh-my-moda-hooks --lib 254 通過 (run 53083773096)；oh-my-moda-agent --lib 1743 通過 (run 53084105526)；oh-my-moda-cli d353_ 1 項通過 (run 53084436391)；d345_ 2 項通過 (run 53084765285)。測試於同一 head 已顯示 PASS，不以「測試可能失敗」作為 FAIL 理由（步驟 4）。

無可重現的缺陷、未達成的驗收條件、安全或資料遺失問題，亦無違反產品原則或 CI 必要規範。D-353、D-345 均符合任務說明與驗收條件，建議合入 main。

備註：
- docs/usage.md:4869 "private-key" 為既存內容，與本 PR 無關，不影響 PASS。
- main.rs 除兩個新 mod 外，尚加入一批 `// dxxx` / `// saxxx` 註解分隔行，屬 repo TESTLIST 避免相鄰插入衝突的約定，非無關改動。
- 本判定僅就程式碼與文件內容；CI build/test/lint 與 merge-guard 最終由腳本另行判定。
