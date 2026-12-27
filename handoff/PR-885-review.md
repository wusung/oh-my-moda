**Task ID:** PR-885-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-021 的 PR #885（swe 分支 `SA-021-swe-20262506`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 882c39e7ac936655fc730b9244f0125282e20869
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-021 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-021-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/PR.diff | 312／43 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-885/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `882c39e7ac936655fc730b9244f0125282e20869`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-885-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 882c39e7ac936655fc730b9244f0125282e20869
**Review：** PASS

SA-021（PR #885，head 882c39e7a）：--bare 裸模式實作（REQ-021，AC-021-01～14）。
- settings.rs：新增 `bare: bool`（serde skip）、`load_with_report_bare()`、`load_layers(..., bare)`；bare=true 時非 managed 層 hooks 全部不執行（FR-021-02）。
- hook_policy.rs：`evaluate(..., bare)` bare=true 時強制 ManagedOnly(AllowManagedHooksOnly)，managed disableAllHooks 仍優先 → Disabled；`HookLayers::apply` 傳入 bare。
- agent.rs：`with_bare(true)` 清空自動探索 claude_md_content（僅保留 --add-dir）、retain 僅 bash/read/edit、設 OMMD_SIMPLE=1/CLAUDE_CODE_SIMPLE=1；`system_prompt_parts` bare 分支僅身分句＋CWD＋Date＋--add-dir 內容＋--append-system-prompt，無 scratchpad/輸出風格/工具指引/環境區塊。
- bash.rs：`bare` 欄位、`with_bare()`，裸模式收到 run_in_background 回 "An unexpected parameter `run_in_background` was provided"。
- args.rs：--bare doc 改寫為 REQ-021 範圍。
- setup.rs/interactive.rs/多個 commands：load_settings/collect_startup_warnings 傳入 bare 參數；collect_startup_warnings 由 --bare 或 launch_var(OMMD_SIMPLE/CLAUDE_CODE_SIMPLE == "1") 決定 bare（不受設定檔 env 區段影響，FR-021-01）。
- 新增測試：agent bare_* 4 個、config hook_policy 3 個、config settings 2 個、d103 no_skills_means_no_listing 改為斷言裸模式無 Skill 工具。
- checks.md：所有 .rs 在 crates/ 內，無 scripts/hooks/.claude/.github/AGENTS.md 改動、無備份暫存檔、無衝突標記、無憑證、無資源／策略路徑。
- merge-platform AC：cargo check --workspace --tests 通過，d015 5/5、d103 14/14、agent bare_* 4/4，其餘失敗為環境相關既有失敗（proxy/TLS/redirect/sandbox/resume/doctor/思考設定/權限規則時序），與裸模式無關。
- 備註：PR.diff 於 settings/tests.rs hunk 結於 `match value {`，未補上下文行，不影響已變更行內容；args.rs --bare doc 列舉 "--system-prompt" 但實際只有 --append-system-prompt，屬文件小誤，不影響功能，判 PASS。
