**Task ID:** PR-1049-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-390 的 PR #1049（swe 分支 `SA-390-swe-20262707`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f666fd9a9b4091ce8c903bb50b1af4adfb8c88dd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-390 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-390-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/PR.diff | 791／42 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f666fd9a9b4091ce8c903bb50b1af4adfb8c88dd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1049-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f666fd9a9b4091ce8c903bb50b1af4adfb8c88dd
**Review：** FAIL
- SA-390｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/agent/claude_md_load.rs `load_into`：移除了 `write_claude_md(cell, loaded.block)`（主分支第 21 行；新貼文 `load_into` 內無此行），指示檔 `block` 不再寫入 `cell`，`read_claude_md` 永遠為 `None` → 主會話與子代理皆失去 CLAUDE.md／managed claudeMd 文字；屬刪除既有行為，且直接使 AC-332-16（子代理僅保留 managed 指示文字）無法達成。
- SA-390｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs `run_subagent`：`run_delegated(exec_agent, queued_prompt.to_string())` 缺少 `&`，而 `preload.rs` 簽名為 `run_delegated(agent: &Agent, prompt: String)` → 型別不相符，無法編譯；CI build/test 通不過，不符合合併必要規範（`agent.rs` 同一呼叫已正確傳 `&exec_agent`）。

**備註：**
- 引用的 CI run 號碼（lib a95fcb750；CLI sa390_ 39c496e6d）非最終 head f666fd9a9，且此環境僅允許 Read/Grep/Glob/Edit 本單，未執行 cargo build/test；上述兩處為靜態讀碼判定，修正後須回最終 head 重跑 CI。
- C1～C7、FR-332-15～17 與 AC-332-13～17 的整合／單元測試已依 AC 補全；`skills`/`omitClaudeMd`/`initialPrompt` 已從 UNSUPPORTED 移除、parse.rs 新增 `startup_fields`、preload／startup 兩新模組、managed 代理的 `instructions` 降為 `None` 等與 REQ-332 一致，不列為缺陷。
- `one_skill_listed_under_two_names_is_sent_once` 是否通過視 `catalog.resolve` 是否以 frontmatter `name` 解析（REQ-291），此環境未實測，列為待驗證，不列 FAIL。
