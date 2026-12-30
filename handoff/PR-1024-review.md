**Task ID:** PR-1024-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-182 的 PR #1024（swe 分支 `SA-182-swe-20262675`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5294209a663b3ef7f4b78260f9bd7512470a8000
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1024/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-182 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1024/PR.diff | 1118／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1024/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1024/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5294209a663b3ef7f4b78260f9bd7512470a8000`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1024-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5294209a663b3ef7f4b78260f9bd7512470a8000
**Review：** PASS

**SA-182 審查摘要**：PR #1024（head 5294209a6）為 REQ-182 第 1 批，新增 `.claude/rules/` 規則檔機制（啟動載入無 `paths` 規則、Read/Write/Edit 碰到符合檔案才按需注入有 `paths` 規則、frontmatter `paths` 解析、brace 展開與 1000/4MiB 預算、symlink 與 trustedExternalRules 信任層、--setting-sources 排除、debug 日誌），並補 sa182_rules CLI e2e 與 config/agent 單元測試。整份 diff 逐段審查：與 REQ-182 與 AC-182-01～04、06～09、11～13 相符；無可重現的正確性缺陷、無刪除既有行為、無與任務無關的改動、未動 scripts／hooks／.claude／.github／AGENTS.md、無 crates/ 外的 .rs、無備份暫存檔、無巢狀重複目錄、無合併衝突標記、無憑證。判定 PASS。

### 備註
- AC-182-08 `paths: [unclosed`：實作照 Claude Code 2.1.358，單行無引號的值會再加引號試一次，成為樣式 `[unclosed`（不匹配任何檔案、不在啟動時載入），不走「視為無 paths、啟動注入＋debug 行」；該差異已在 PR 說明與 SA-182 筆記列為與 CC 的已知差異，該規則不會被注入，無功能誤差。清單項目形式的 YAML 錯誤（如 `paths:\n  - **/*.ts`）仍走啟動注入＋frontmatter-error，unit 與 e2e 測試皆有涵蓋。
- User 層規則的外部符號連結不受 trustedExternalRules 限制（照 Claude Code 不限位置）；白名單制僅約束 project 層，與 FR-182-08 文字有出入，PR 說明「與規格或 Claude Code 不同之處」節已列。
- `ScopedRule.applies` 會用 canonicalize 後的 `real` 路徑比對：專案內 symlink 目錄可正確匹配；若以專案外 symlink 讀回專案內檔案，也會觸發注入，與 FR-182-04「ommd 也不觸發」不符，屬極端邊際情境，無資料遺失，建議後續對齊（claude_md/rules.rs:308-312、loop_/rule_files.rs:1056-1057）。
- FR-182-04 Bash 觸發（AC-182-05）、claudeMdExcludes（AC-182-10）、--add-dir 載入規則（AC-182-14）劃歸第 2 批，本 PR 只做 Read/Write/Edit，不列為缺陷。
