**Task ID:** PR-1187-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-353 的 PR #1187（swe 分支 `D-353-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 15d37bf175714ee475e9558027dc69fa1389a471
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-353 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-353-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/PR.diff | 244／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1187/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `15d37bf175714ee475e9558027dc69fa1389a471`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1187-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 15d37bf175714ee475e9558027dc69fa1389a471
**Review：** PASS

D-353（合併 D-345，PR #1187 head 15d37bf175，9 檔 +244/−19）：全任務通過，改動與任務標題及合併單驗收條件一致，無可重現缺陷。

- D-353（Stop hook stderr 只印一次）：`oh-my-moda/crates/oh-my-moda-hooks/src/hook/stop.rs:130-134` 的 `failed()` 不再把 `format_hook_failure` 已含 stderr 的摘要後面再附加一次 `detail`（stderr），改為只輸出 `(摘要)`；`format_hook_failure`（`hook.rs:372`）本身已將 stderr 納入 `hook failed with exit code {c}: {detail}`，故 hook 的 stderr 在警告訊息中僅出現一次；判定邏輯、結束碼、每個 hook 每個會話一次的警告頻率皆未變。新增 `tests/it/d353_stop_warning_once.rs` 與 `stop/tests.rs` `d353_failure_text_appears_once` 驗證。
- D-345（--bare 套用所選代理）：`agent.rs` 裸模式分支委派給新模組 `system_prompt_bare.rs`，移除僅此處用的 `use chrono::Local`（新模組自行 import）。`system_prompt_bare::parts` 以 `replacement_prompt()`（`session_prompt.rs:6`，由 `--agents`/`--agent` 選定的代理提供；無代理時回傳 None）取代身分句，無 `--agent` 時仍用 `You are ommd, an AI assistant running in the terminal.`；CWD、Date、`--append-system-prompt` 保留，不加 scratchpad／輸出風格／工具使用指引／環境區塊，符合 FR-021-08；`--system-prompt`（system_prompt_replace）優先於裸模式，順序未變。新增 `tests/it/d345_bare_agent.rs` 2 項驗證。
- module_lint：`tests/it/main.rs` 依字母序註冊 `mod d345_bare_agent;` 與 `mod d353_stop_warning_once;`（另加 `// d345`、`// d353` 佔位符），與合併 main 後的 `sa384_plugin_mcp`、`sa384_plugin_mcp_policy` 並存，無重複註冊。
- CI：merge-platform 引用 QUICK PASS（d353 run 53108748830 1 項；d345 run 53109045228 2 項），CI 已顯示 PASS，不得以測試作 FAIL 理由；先前 lint 違規（d420/sa415 未註冊）已由 commit 70be9a0926 登記 mod 清除。
- 清潔度：無合併衝突標記、無備份／暫存檔、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源／策略路徑、無實際憑證（checks.md 的 docs/usage.md:4878 是 CLAUDE_CODE_CLIENT_KEY mTLS 文件說明，預先存在且不在本 diff 範圍）、無與任務無關的改動。

文件：`docs/notes/swe/D-353.md` 新增兩筆 swe 筆記（衝突根因／教訓、CI lint 違規與修正）；`docs/usage.md` 補 `--bare --agent` 說明。

**備註：**
- D-345 刻意變更 `--bare` 身分句：有 `--agent` 時以所選代理內文取代，表面偏離 REQ-021 FR-021-08「身分句固定」，但即該子任務目的；無 `--agent` 時行為不變，不列為 FAIL。
- checks.md 的 private-key 可疑項屬文件內容（mTLS 憑證變數說明），非實際憑證，不列為 FAIL。
