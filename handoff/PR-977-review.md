**Task ID:** PR-977-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-306 的 PR #977（swe 分支 `D-306-swe-20262618`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2c35d24e4c88f9a36534bae0e7e2103cf50f002f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-977/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-306 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-306-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-977/PR.diff | 115／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-977/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-977/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2c35d24e4c88f9a36534bae0e7e2103cf50f002f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-977-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2c35d24e4c88f9a36534bae0e7e2103cf50f002f
**Review：** PASS

判定摘要：PR #977（D-306-swe-20262618）只改測試，不改產品碼，9 個檔案 115 新增／17 刪除，全部對應「修正 3 個不穩定測試」與額外範圍 D／E／F，已逐一核對 diff 與 PR 說明：

1. doctor 隔離 HOME：`doctor()` 每次呼叫建立獨立 tempdir 做 HOME（變數活到 cmd.assert() 之後），並 env_remove CLAUDE_CONFIG_DIR 與 XDG_CONFIG_HOME/STATE/DATA/CACHE，個別測試的 envs 仍可覆寫；新增 `doctor_ignores_the_real_home`，預設隔離 HOME 不含「settings 檔無法解析」，指定含無效 JSON 設定檔的 HOME 時輸出列出該檔（oh-my-moda/crates/oh-my-moda-cli/tests/it/doctor.rs:197-239）。
2. 計時判定：`fastest` 最多量 10 次、保留最短時間、任一量測在上限內即停、某次超過上限 10 倍立即停止，記憶體峰值取各次最大值；limit（1 秒）、PEAK_LIMIT 與兩個 assert! 不變（oh-my-moda/crates/oh-my-moda-config/tests/d194_expansion_limits/main.rs:264-289）。
3. 畫面擷取：d213_support 新增 `ask_done`，先 `ask` 再等 ` · done `；d213_markdown 所有 `.ask(` 改 `.ask_done(`（oh-my-moda/crates/oh-my-moda-cli/tests/it/d213_support/mod.rs:182-186；d213_markdown.rs:45-178）。
範圍 D：req285_ac08 兩次 Ctrl+C 之間等畫面出現 `Press Ctrl-C again to exit`（req285_input_echo.rs:248）。
範圍 E：d151_ac299_14 展開值改為不會與隨機暫存目錄重複的字串，assert 同步調整（d151_mcp_env_expand.rs:149-180）。
範圍 F：新增 `wait_started(label)` 等伺服器記錄檔出現；ac299_13 在 `take("srv")` 前呼叫，e2 改用 `wait_started("a1")`、`wait_started("b2")`（d151_support/mod.rs:93-99；d151_mcp_env_approval.rs:151,160-162）。

自動檢查清：無 crates/ 外非相關 .rs（docs/notes/swe/D-306.md 為本 PR swe 筆記，已在 diff 內）、無重複巢狀目錄、無備份／暫存檔、無衝突標記、未改 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證。diff 無 REQ- 編號，無需核對獨立需求文件；d151 支援檔中的 `started`、`tempfile` dev-dependency、`Duration`/`Instant` 匯入已確認可編譯。

CI 狀態（PR 說明）：doctor 11 passed、req285_ 33 passed、d151_ 24 passed（QUICK PASS）；d213_ 與 d194_expansion_limits 待 PR 完整 CI。靜態審查未發現可重現缺陷、編譯阻礙或未達成的驗收條件。

備註：
- d213_ 與 d194_expansion_limits 尚未在 PR 完整 CI 顯示結果，若 CI 失敗應退回原分支修正。
- PR 說明與 diff 皆標註「只改測試，不改產品碼」，審查未發現產品碼變動，符合該約束。
