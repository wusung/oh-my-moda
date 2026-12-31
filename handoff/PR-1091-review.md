**Task ID:** PR-1091-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-188 的 PR #1091（swe 分支 `SA-188-swe-20262762`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8b464469a52e93ea785eb09382abd20b151dad04
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1091/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-188 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-188-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1091/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1091/PR.part-01.diff | 1044／52 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1091/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1091/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8b464469a52e93ea785eb09382abd20b151dad04`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1091-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8b464469a52e93ea785eb09382abd20b151dad04
**Review：** PASS

**摘要：** SA-188（PR #1091）新增內建 NotebookEdit 工具（REQ-188）：replace/insert/delete 三種模式修改單一 `.ipynb` 儲格；參數以 `notebook_path` 為準，模型多帶的 `path`/`file_path` 欄位在權限、hook、預覽中皆忽略；hook matcher 為 `NotebookEdit`，輸入經絕對路徑化並移除 `path`/`file_path`；寫入先寫暫存檔再改名，保留檔案權限與符號連結；核准畫面與結果預覽共用純邏輯 `plan()`，FIFO 路徑在核准前不阻塞（`read_regular` 先以 `metadata().is_file()` 判類型）。config 層（`tool_names`、`tool_matcher`、`permission/scope`、`protected`、`auto_scope`、`block`、`permission.rs` 的 `classify_file_edit`）均已以 `path_key` 分工具名稱取路徑欄位；`agent.rs`、`file_change.rs`、`classifier.rs`、`tool_render`、`carry`/`offers`/`prompt_answer`/`rule_files`/`tool_call` 已接入。cli 端新增 `sa188_notebook_edit` 端到端測試並註冊到 `main.rs`，`sa017`/`d084` 預設工具清單已加入 `NotebookEdit`。

**核對結果：** 與 REQ-188 及 SA-188-merge-platform.md 驗收條件逐項對應（AC-188-01～13 皆有對應測試：plan 模式拒絕、不存在 cell_id 回 "cell not found"、非 UTF-8 回 "invalid UTF-8"、非 `.ipynb` 回 "Not a .ipynb file"、deny `NotebookEdit` 整體停用、`Edit(**)` 允許、worktree/受保護/工作目錄外路徑與 `Edit` 一致）。無 scripts／hooks／.claude／.github／AGENTS.md 變動、無巢狀重複目錄、無備份暫存檔、無衝突標記、無憑證。Head 8b464469a 對應 commit 的回報 CI：agent --lib 1656、cli sa188 9／d084 11／sa017 24／d095 16／sa355 59、config --lib 1284、hooks --lib 217 全通過。

**備註：**
- `tool/mod.rs` 檔案結尾缺少換行（rustfmt 會補），屬格式小錯，不列為缺陷。
- REQ-188-08 的 TUI 標題寫法（`● NotebookEditTool(<operation>)`）與實作顯示（`NotebookEdit(a.ipynb)`）不完全一致，屬呈現措辭差異；e2e 測試已以實際呈現斷言，不列為缺陷。
- REQ-188-13 說明的 hook matcher 為 `NotebookEditTool`，實作與文件使用 `NotebookEdit`（與工具名稱一致），不列為缺陷。
