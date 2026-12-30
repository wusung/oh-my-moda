**Task ID:** PR-1024-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-182 的 PR #1024（swe 分支 `SA-182-swe-20262675`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a4477fe7e22b6272861632e944dfd0c3841034ef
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a4477fe7e22b6272861632e944dfd0c3841034ef`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1024-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a4477fe7e22b6272861632e944dfd0c3841034ef
**Review：** PASS

SA-182（PR #1024）實作 `.claude/rules/` 規則檔（REQ-182 第 1 批）：啟動時載入無 `paths` 規則，user 層先於 project 層、各依路徑排序，接在指示檔之後；有 `paths` 規則於 Read/Write/Edit 碰到符合檔案時按需各段對話注入一次，壓縮後重置、恢復會話不重複；frontmatter 僅讀 `paths`、大括號展開 1000 樣式／4 MiB 預算、symlink 與循環偵測、專案外規則需 trustedExternalRules（user/managed 層、帶 `paths` 恆不載入）、網路路徑不跟隨、`--bare`/`--safe-mode` 略過、`--setting-sources` 未列的層略過，debug 僅記錄路徑與結果。24 檔 diff 全屬本任務，無 crates/ 外的 .rs、無備份暫存檔、無巢狀重複目錄、無 scripts／hooks／AGENTS.md 改動、無憑證、無合併衝突標記。CI：同一 head 上 config 單元 1168＋整合 127、agent 單元 1341＋整合 291、cli 單元 253 全過；cli 整合 2907 過、1 項 d252 視窗縮放殘字為既知缺陷（同 commit 重跑三次皆過，已登錄），不作 FAIL 理由。本批次驗收條件 AC-182-01～04、06～09、11～13 有 cli/agent/config 單元測試與 sa182_rules 整合測試覆蓋；AC-182-05（Bash 觸發）、AC-182-10（claudeMdExcludes）、AC-182-14（--add-dir）已於 PR 說明劃歸第 2 批，不在本單判定範圍。

**備註：**
- AC-182-08 已知偏差（平台文件「與規格或 Claude Code 不同之處」已記載，採 Claude Code 2.1.358 實測行為）：單行未加引號的 `paths: [unclosed` 被 frontmatter `quoted()` 救回為合法 YAML 字串，因此規則被當成有 `paths` 的按需規則（樣式 `[unclosed` 不匹配任何檔案），不會在啟動時注入，也不會輸出 frontmatter-error debug 行；`claude_md/rules/frontmatter.rs:508-516`。多行 YAML 語法錯誤（例如 `paths:\n  - **/*.ts`）則正確走啟動注入＋debug 錯誤一行。
- `load_session_block`（claude_md_load.rs:13）在本 PR 之後已無呼叫者（agent.rs、claude_md_reload.rs 已改用 `load_into`），會產生 dead-code 警告，建議移除或加 `#[allow(dead_code)]`；不阻塞合併。
