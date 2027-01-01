**Task ID:** PR-1187-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-353 的 PR #1187（swe 分支 `D-353-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3ec5fdd8bc8db3126b9e840544e09bc395ff56b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-353 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-353-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/PR.diff | 139／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3ec5fdd8bc8db3126b9e840544e09bc395ff56b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1187-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3ec5fdd8bc8db3126b9e840544e09bc395ff56b3
**Review：** PASS

本 PR #1187（head 3ec5fdd8bc，已以 git merge main 解決與 main 的合併衝突，無衝突標記）併入 D-353 與 D-345，審查範圍為 9 個檔（139 新增／19 刪除），均屬任務相關，無 scripts／hooks／.claude／.github／AGENTS.md 變更，無 crates/ 外 .rs，無備份暫存檔，無新增憑證。

D-353（Stop hook 失敗警告 stderr 只印一次）：`oh-my-moda/crates/oh-my-moda-hooks/src/hook/stop.rs:138-143` 的 `failed()` 不再在 `format_hook_failure()` 摘要（已含 stderr）之後重複附加 stderr，警告文字內每個 hook 每個會話只出現一次；新增 `hook/stop/tests.rs::d353_failure_text_appears_once` 與整合測試 `d353_stop_warning_once.rs` 覆驗。

D-345（`--bare` 下 `--agent` 套用所選代理系統提示）：`agent.rs` 裸模式分支委派給新檔 `agent/system_prompt_bare.rs`，身分句改用 `replacement_prompt()`（有所選代理）或內建句，CWD、Date、`--append-system-prompt` 照舊，工具限制由 `tool_filter::apply` 與 `--bare` 無關；`use chrono::Local;` 已從 `agent.rs` 移除並由新檔自行引用，無編譯遺失。新增整合測試 `d345_bare_agent.rs`（含無 `--agent` 與不存在代理的對照）。

驗收條件：`tests/it/main.rs` 已註冊 `d345_bare_agent`、`d353_stop_warning_once`，並保留 `d420_session_start_long`、`sa415_param_rules`（含 `// d420`、`// sa415` 註解），滿足 module_lint；`docs/usage.md` 已補充 `--bare --agent` 行為說明，`docs/notes/swe/D-353.md` 補 2b 筆記。CI 結果（d353_ 1 項、d345_ 2 項 QUICK PASS；module_lint OK）由 merge-guard／build-test-lint 腳本另行判定，本審以程式碼與驗收條件一致性判定 PASS，不列 FAIL。

**備註：**
- docs/usage.md:4881 的 private-key 標記為預先存在內容，本 PR 僅動第 241～252 行附近，未引入，不列為 FAIL。
- REQ-021 FR-021-08 將裸模式身分句固定為內建句，D-345 以 `--agent` 代理內文取代身分句，屬任務說明明示併入的設計變（D-345 同併），非實作缺陷。
- 新增測試檔皆 `#![cfg(target_os = "linux")]`，與目標平台一致。
