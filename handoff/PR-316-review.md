**Task ID:** PR-316-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-099 的 PR #316（swe 分支 `SA-099-swe-20261693`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 29934dab971a8b4ee9b7473750e7d2a0a441e685
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-316/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-099 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-316/PR.diff | 403／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-316/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-316/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `29934dab971a8b4ee9b7473750e7d2a0a441e685`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-316-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 29934dab971a8b4ee9b7473750e7d2a0a441e685
**Review：** PASS

本審查已讀完 checks.md、files.txt、PR.diff（全檔）、SA-099-merge-platform.md 與 REQ-080-context-command.md，並比對新增模組與既有 crates/oh-my-moda-cli/src/commands/context.rs。改動僅限本任務：新增 crates/oh-my-moda-agent/src/context_command.rs（391 行 ≤ FILE_MAX 800）、slash_commands.rs 僅保留 /context 分派與說明欄（634 行 ≤ 800）、lib.rs 依字母序註冊 pub mod context_command、Cargo.toml 補 console（workspace 已宣告 console = "0.15"）、docs/notes/swe/SA-099.md 撰寫 swe 筆記。未觸碰 scripts／hooks／.claude/.github/AGENTS.md，無巢狀重複目錄、備份暫存檔、衝突標記或憑證；crates/ 外唯一改動為 docs/notes/swe/SA-099.md。REQ-080 驗收條件比對：AC-080-01 網格與各類別百分比及已用/上限總計；AC-080-02 top 佔用項目並附含 /compact 的可執行建議；AC-080-03 超限時顯示超出量與釋放空間指令；AC-080-04 all 模式逐項明細已於渲染層支援，ommd context all 由既有 CLI 入口提供，slash 命令預設為壓縮網格；AC-080-05 終端寬度小於 60 欄降級為列表。未發現邏輯錯誤、使用者輸入 unwrap/panic、錯誤被吞沒、刪除既有行為或與任務無關的改動；handle_context_command 回傳型別與 slash_commands.rs match 臂一致。判定 PASS，可合入 main。
