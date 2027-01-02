**Task ID:** PR-1154-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-407 的 PR #1154（swe 分支 `D-407-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2b7ca9e10ea1a430d165fbb3ad65ea6617e157f7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-407 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-407-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/PR.diff | 112／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1154/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2b7ca9e10ea1a430d165fbb3ad65ea6617e157f7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1154-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2b7ca9e10ea1a430d165fbb3ad65ea6617e157f7
**Review：** PASS

D-407（PR #1154，單一任務）符合合併單驗收條件：worktree 已 `git merge main` 並提交，HEAD 2b7ca9e10e 以 main 為祖先；quick_test.py `oh-my-moda-cli d407_` QUICK PASS（run 53274820147，2 passed）；同一張 PR #1154 已重推供重審，未合併亦未移除 worktree。

實作與 REQ-007 skills 規格（frontmatter 布林值，AC-007-BOOL-01／02）一致：`true`/`yes`/`on`/`1` 不分大小寫且可加引號者為真；欄位存在但非真值（含空值、`false`/`no`/`off`/`0`/`maybe`/`[true]`/`{a: 1}`/`2`）一律為否；欄位不存在才套預設（`disable-model-invocation` false、`user_invocable` true）。`frontmatter.rs` flag 閉包已改為 `scalar(v).is_some_and(truthy)`，`text()` 仍保留於 name/description；`frontmatter/tests.rs` 與新增 `tests/it/d407_skill_flags.rs` 分別為單元與整合測試，並在 `tests/it/main.rs` 依字母序註冊，同時移除合併殘留的重複 `mod d408_subagent_send;`（修正 `error[E0428]`）。`docs/usage.md` 已補 v0.12.0 行為變更說明（`user-invocable:` 留空者現在不能由使用者呼叫）。

未發現明顯正確性缺陷、未刪除既有行為、亦無與任務無關的改動。無 scripts／hooks／.claude／.github／AGENTS.md 變動，無資源類／策略面路徑（毋須使用者 GitHub 合併），無憑證、無備份／暫存檔、無巢狀重複目錄、無衝突標記，crates/ 外亦無 .rs。

備註：
- docs/usage.md:4921 出現的 "private-key" 為既存 mTLS 環境變數說明（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），未被本 diff 觸及，非 D-407 問題，PASS 不受影響。
