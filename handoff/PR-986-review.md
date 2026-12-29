**Task ID:** PR-986-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-186 的 PR #986（swe 分支 `D-186-swe-20262627`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cc6e3542163fac9a691bf415c4c945c87cce3e63
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-986/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-186 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-186-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-986/PR.diff | 257／51 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-986/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-986/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cc6e3542163fac9a691bf415c4c945c87cce3e63`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-986-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cc6e3542163fac9a691bf415c4c945c87cce3e63
**Review：** PASS

D-186 / PR #986 共 21 檔（+257/−51），未碰到 scripts／hooks／.claude／.github／AGENTS.md，無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。實作與任務標題「過濾外部文字的終端控制字元」相符：端點錯誤（app.rs、print_failure.rs、turn_error.rs、session_agent.rs、setup.rs、default.rs）、模型清單（app.rs、interactive.rs handle_model_command）、斜線命令輸出（新增 interactive/slash_output.rs，預設整段過濾，僅 /clear /new /reset /context 四個 ommd 自身命令印原文）、`/copy` 路徑顯示（copy_command.rs、picker.rs 改用 visible_inline，實際寫檔仍用原始路徑）、auto-mode critique（critique.rs）、mcp get 伺服器訊息（mcp/get.rs）、session logs（session/logs.rs）均在終端顯示時經 terminal_text::for_stdout/for_stderr 過濾；stdout/stderr 不是終端（導向檔案、管線、JSON）時維持原文。docs/usage.md 安全提醒已隨 v0.12.0 / D-186 擴充，與實作一致。新增 d186_terminal_controls.rs 7 項測試（OSC 0/52、清除畫面、C1、夾帶中文與 emoji；PTY 與管線兩種情形），並將 d181_terminal_text.rs 共用輔助函式（start_stub/read_request/text/Sandbox/Tui 等）設為 pub(crate) 供複用。d181 與 quick_test.py 六組 55 項 AC 為平台端執行項目，靜態審查未發現會導致測試失敗的問題。

**備註：**
- PR 說明稱 d181_terminal_text.rs「修正攻擊文字為真實控制字元」，但本 diff 對該檔只改 pub(crate) 可見度；該檔既有 ATTACKS 已用真實 ESC（如 `\x1b]0;D181\x07`），與 D-186 無衝突，屬文件描述與實際改動不完全對齊，非缺陷。
- oh-my-moda/docs/requirements/sa 無與 D-186 對應的 REQ 編號，無 REQ 驗收條件需對照。
- quick_test.py 六組／55 項 AC 及 docs/test-reports/D-186.md、docs/qa/D-186.md 由 platform 在 CI 後產出，非本 PR 改動範圍。
- slash_output 僅四個命令豁免過濾，後續新增斜線命令預設全段過濾，為設計取捨（已在 docs/notes/swe/D-186.md 說明）。
- d186 測試模組標註 `#[cfg(target_os = "linux")]`，非 Linux 平台不編譯此模組。
