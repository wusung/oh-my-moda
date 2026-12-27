**Task ID:** PR-885-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-021 的 PR #885（swe 分支 `SA-021-swe-20262506`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8d15f433dd63e7e89ae658c905bbf0fe7273d946
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-021 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-021-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/PR.diff | 298／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8d15f433dd63e7e89ae658c905bbf0fe7273d946`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-885-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8d15f433dd63e7e89ae658c905bbf0fe7273d946
**Review：** PASS

核對結果（SA-021，單一任務）：24 個檔案，298 增／41 刪，與 files.txt 一致。逐條核對 AC-021-01～14 與 REQ-021（REQ-021-bare.md）：
- AC-021-01／04／05：setup.rs collect_startup_warnings 以 `--bare` 或 launch_var(OMMD_SIMPLE / CLAUDE_CODE_SIMPLE == "1") 決定 bare；專案／local 層 settings `env` 區段不啟用 bare，僅啟動環境與 CLI 旗標；load_with_report_bare 記錄 settings.bare；agent.rs with_bare 在此程序與子程序環境將兩變數皆設為 1（unsafe set_var）。✓
- AC-021-02／03／10：hook_policy::evaluate 新增 bare 參數，bare=true 強制 ManagedOnly(AllowManagedHooksOnly)；managed disableAllHooks=true 仍優先 → Disabled；HookLayers::apply 傳入 bare，非 managed 層 hooks 不執行。✓
- AC-021-06：with_bare retain 僅 bash/read/edit；測試 bare_keeps_only_bash_edit_read。✓
- AC-021-07：bash.rs invoke 於 bare 且 args 含 run_in_background 時回 "An unexpected parameter `run_in_background` was provided"；測試 bare_bash_rejects_run_in_background。✓
- AC-021-08／14：system_prompt_parts bare 分支僅身分句＋CWD＋Date（再疊加 --append-system-prompt），無 scratchpad／輸出風格／工具使用指引／環境區塊；測試 bare_system_prompt_parts。✓
- AC-021-09：with_bare 清空 claude_md_content（自動探索的 CLAUDE.md／AGENTS.md），僅保留 --add-dir 指令檔；測試 bare_clears_claude_md。✓
- AC-021-11：settings `env` 區段不得啟用 bare，僅 launch_var／CLI 旗標可。✓
- AC-021-12：args.rs `--bare` doc 已改寫為 REQ-021 範圍（--help 輸出）。✓
- AC-021-13／14：cargo check / module_lint / 測試件數（config 912、cli 218、agent 759）以 merge-guard 與 CI 最終判定為準；本 review 所見 diff 中 evaluate/apply/load_settings/collect_startup_warnings 所有呼叫端皆已補 bare 參數，無遺漏站。✓
- 其餘 FR-021-05（skills／命令／子代理不載入）、FR-021-06（MCP 僅 --mcp-config）、FR-021-09（auto memory／背景工作關閉）屬既有機制或非本 diff 變更範圍，未在此單列為缺陷。

備註：
- PR.diff 尾端在 settings/tests.rs hunk 結於 `match value {`，未補上下文行；不影響已變更行內容，但若平台腳本需完整 diff，建議重新產出。
- args.rs `--bare` doc 列舉 "Explicitly provide context via --system-prompt..."，但 args.rs 僅有 --append-system-prompt（args.rs:136），無 `--system-prompt` 旗標；屬文件小誤，不影響功能，建議補齊或刪除該項。
- 筆記說明本機無法產出二進位做黑箱驗收（cargo-gate 擋 cargo build），AC-021-01～14 的 end-to-end 以 Rust 單元測試 + tests/acceptance CI 驗收腳本為證；merge-guard 最終以 CI 結果為準。
- 其餘（文件小錯、設計取捨、既存問題、推測性風險）均列於本備註，不列 FAIL，判定維持 PASS。
