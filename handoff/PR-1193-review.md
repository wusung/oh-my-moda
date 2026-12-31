**Task ID:** PR-1193-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-384 的 PR #1193（swe 分支 `D-384-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6d89887c27ec5cdc74139276b2b39ae4c80a8a87
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-384 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-384-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/PR.diff | 377／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6d89887c27ec5cdc74139276b2b39ae4c80a8a87`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1193-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

### 判定：D-384 / PR #1193
**Head：** 6d89887c27ec5cdc74139276b2b39ae4c80a8a87
**Review：** PASS

實作與 REQ-203 FR-203-01 及 AC-203-01（PM 2027-01-01 裁決：互動詢問、`-p`／遠端拒絕、`allow` 不略過、`deny` 優先、受保護路徑互動詢問／`-p` 拒絕）逐條對齊：
- `plan_gate.rs`：新增 `can_ask`（非 headless、stdin 為 TTY、無 local_approver、`prompts != Deny`）、`PlanWrite::{Ask, Refuse, Other}` 與 `plan_write()`；`write`/`edit` 在可詢問時回 `Ask`，`-p` 與遠端控制回 `Refuse`。
- `tool_permission.rs`：plan 判定改為 `Ask → 不攔截（落入一般流程由 TUI 詢問）`、`Refuse → plan_denial 回「Cannot write to <路徑> while in plan mode.」`、`Other → 既有 !plan_guarded 規則`；`Allow`/`HookAllow` 命中 `Ask` 時改為 `d009_manual_reason::on_prompt_permission` 詢問，不自動放行；主會話計畫檔豁免加 `!self.is_subagent`（子代理寫主會話計畫檔必須先詢問）。
- 文件：`docs/usage.md` plan mode 行說、`args/help.rs` `--help` 說明同步更新。
- 測試：新增 `d384_plan_write_asks.rs`（寫/edit 詢問與允／拒、第二次寫再詢問、deny 規則不詢問、子代理詢問、主會話計畫檔不詢問／子代理詢問、受保護路徑互動詢問、`permission-prompts` none/auto、遠端不詢問、`-p` 帶核准工具不寫入、PreToolUse allow 仍詢問）；更新 `d313`、`d314`（換會話後舊計畫檔改詢問）、`d176`（回應 write 詢問）、`sa203_redo_plan_toggle`（固定 `-p`）、`protected_paths`（`-p` 受保護路徑拒絕）；`main.rs` 註冊新模組。
- CI（head cb6d4b9895，即本 head 之前；2ff5d69563 僅改文件）：d384_ 12 項、d313_ 7 項、d314_ 18 項、sa203_ 4 項、oh-my-moda-agent --lib 1736 項全部通過。HEAD 額外提交 6d89887c27 僅讓 d176 測試回應新的 write 詢問，未改測試語義；build/test/lint/merge-guard 由合併腳本另行判定。

### 備註：
- checks.md 所列 docs/usage.md:4845「private-key」疑似憑證不在本 PR 改動行內（本單改動約 592-593 區），屬既存內容，不列為缺陷。
- 遠端控制（local_approver）未在本機終端機實測，REQ-203 已裁決「維持拒絕」，實作如設計；sa 實測若有出入，以 sa 裁決為準。
- 無 FAIL 項；不得以「同一 head CI 尚未跑完」作為 FAIL 理由（cb6d4b9895 已顯示相關測試 PASS；HEAD 僅補 d176 測試回應與文件）。

(審查結束)
