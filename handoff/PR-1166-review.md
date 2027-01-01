**Task ID:** PR-1166-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-413 的 PR #1166（swe 分支 `D-413-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e860dff432bd5fac2eb916be8d3e1388b1b6c5ea
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-413 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/PR.diff | 447／446 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e860dff432bd5fac2eb916be8d3e1388b1b6c5ea`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1166-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e860dff432bd5fac2eb916be8d3e1388b1b6c5ea
**Review：** PASS

本 PR（D-413，swe-20262796，head e860dff432）實作 REQ-007 PM 裁決（2027-01-01）：使用者叫用技能只載入 SKILL.md 內文，不直接執行 run.sh/frontmatter `script`；腳本改由模型以 Bash 執行或以內嵌命令寫在內文中，兩者皆走權限、沙箱與 managed 設定。審查範圍：18 個檔案，diff 447 新增／446 刪除。

核對結果：
- crates/ 淨刪除：skills.rs 移除 `execute_skill`、`retry_on_etxtbsy`、`resolve_script`、`script_path`/`timeout` 欄位與 `DEFAULT_TIMEOUT_SECS`/`MAX_TIMEOUT_SECS`；slash_commands.rs 與 top_level_skill.rs 改走 `Launch` 展開流程，顯示內文而非執行；skills/tests.rs 移除腳本執行斷言與 `retry_on_etxtbsy` 測試。所有殘留引用（plugin/details.rs、plugin/install/tests.rs、`handle_skill_doctor`、`list_installed_skills` 的 `is_executable`）已同步移除或改寫；全庫無殘留呼叫者。
- scripts/callsites.json 已同步下修（spawn agent/skills.rs 1→0；tool-invoke slash_commands.rs 2→1；top_level_skill.rs 1→0），與 callsite_lint 期望一致；module_lint 不受此 PR 影響。
- 新增 d413_skill_script.rs（13 測試）覆蓋 `/skill` 與 `/<名>` 不執行腳本、警告提示、內嵌命令受權限/沙箱/managed 管制、外掛技能、auto_load 開關、stream-json 與 TUI 呼叫；main.rs 已以字母序註冊 `mod d413_skill_script;`。
- docs/usage.md、docs/skills.md、docs/notes/swe/D-413.md 同步更新，與 REQ-007「附腳本的技能不直接執行」段落一致；PR 紀錄已寫入「大量刪除」說明，符合 merge-guard >150 行門檻。
- checks.md 自動檢查：無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記；scripts/callsites.json 異動屬本任務預期；docs/usage.md:4865 疑似憑證為既存內容，本 PR 未觸及，不列為問題。
- 可合併性：head e860dff432 已在 worktree 內與 main 解衝突並 commit；GitHub quick-test 53078933167 QUICK PASS（11 passed，0 failed）。

備註：
- d413_skill_script.rs 13 個測試未由本審查直接執行（審查唯讀，不編譯、不跑 CI）；以 quick_test/CI 彙總結果為準，若後續 CI 顯示該模組失敗，應退回修正。
- `resolve_skill` 可在未明確 `/skill load` 時找到 `skills.paths` 技能，故該來源的隱含 `run.sh` 會提示「不再自動執行」；與 `.claude/skills` 不提示之區隔為設計取捨，非缺陷。
- 附腳本技能每次被使用者叫用時印一行警告，屬設計（D-413 筆記：只在使用者叫用時印一行）。
