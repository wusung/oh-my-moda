**Task ID:** PR-408-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-009 的 PR #408（swe 分支 `D-009-swe-20261865`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9aebc296704497a8faf654ed75bfb54ade84f0e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-408/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-009 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-009-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-408/PR.diff | 38／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-408/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-408/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9aebc296704497a8faf654ed75bfb54ade84f0e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-408-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9aebc296704497a8faf654ed75bfb54ade84f0e6
**Review：** PASS

D-009 單一任務，diff 共 3 檔（+38/-3）：新增 `docs/notes/swe/D-009.md` 筆記、新增 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/d009_manual_reason.rs` 模組與 `on_prompt_permission` 函式、`loop_.rs` 將 inline `Decision::Prompt` 分支改為委派該函式並宣告 `mod d009_manual_reason;`。

實作符合驗收條件：deny/auto 路徑在 Manual 模式下（非純 Manual，即 `deny_instead_of_prompting` 或 `prompts ≠ User`）原因語句替換為「per-call approval required」，不再殘留 Manual mode 說詞；純 Manual 模式（`prompts=User` 且非 `deny_instead_of_prompting`）保留原 `reason`；拒絕／放行行為本身不變。所有引用變數（`mode`、`prompts`、`mapped`、`settings.permissions.deny_instead_of_prompting`、`reason`）皆在 `permission_gate` 作用域內；類型 `PermissionMode`、`PermissionPrompts` 來自 `oh_my_moda_config::settings`，`ToolPermission` 經 `super::` 取得，均正確。無 unwrap 吞錯、無備份/暫存檔、無巢狀重複目錄、無衝突標記、無憑證、無 scripts/hooks/.claude/.github/AGENTS.md 變動、無與任務無關的改動。本單未見 REQ 編號，無需另行查閱需求文件。

CI lint 與 cargo check/test 由平台腳本另行判定，本審查僅就程式碼正確性與驗收條件符合性判定 PASS。
