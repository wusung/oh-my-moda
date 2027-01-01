**Task ID:** PR-1140-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-346 的 PR #1140（swe 分支 `D-346-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 55a44698622b8f0cf86fc22793e5eb84461b6332
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/PR.diff | 287／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `55a44698622b8f0cf86fc22793e5eb84461b6332`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1140-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 55a44698622b8f0cf86fc22793e5eb84461b6332
**Review：** PASS

本 PR（D-346、D-348；12 檔，+287/−41）全部讀完，並核對 REQ-309（SA-346，FR-309-13／14）與 D-346 合併單的驗收條件：

- `--permission-prompts none`、`permissions.denyInsteadOfPrompting`、`auto` 模式命中 ask 規則時，`PermissionRequest` hook 照常執行並可核准；沒有核准則拒絕，不開詢問畫面（`loop_/permission_request.rs` `asks_hook` 不再以 `deny_instead_of_prompting` / `prompts == Deny` 排除；`someone_answers` 在該兩種情況皆為假；`d009_manual_reason` 收到 `asks_hook` 時回 `NeedsPrompt` 進入 hook 路徑；`denied_instead_of_prompting` 補沒核准時的固定拒絕，`none` 的訊息由 `prompt_answer.rs:128-130` 的 `NONE_DENIED_MESSAGE` 給出，與需求「none 的固定訊息」一致）。
- 一律詢問類損失（`auto` 進入 worktree 等）仍不可由 hook 核准（`may_approve` 與 `unclassified` 守門）；分類器未給出結果時 hook 不得代替核准。
- 多個 hook：`deny` 立即拒絕並優先；多個 `allow` 採最先完成者及其 `updatedInput`，與設定順序無關（hooks crate `run_permission_request` `first_allow`；hooks crate 測試已由「設定順序最後一個」改為「最先完成者」）。
- `updatedInput` 改寫後在 `auto` 模式重新判定，分類器失敗則拒絕（`approve_rewritten` 新增 `unclassified` 與 `denied` 分支）。
- 測試：新增 `sa346_permission_unattended.rs` 涵蓋六種無人回答但有詢問的情況（核准／不作決定／拒絕與訊息）、關鍵路徑刪除不得由 hook 核准、`auto` 一律詢問損失由使用者保留、改寫後重新分類；`sa346_permission_request.rs` 移除已不適用的「不詢問」斷言，hooks crate 測試對應更新。合併單援引的 CI（sa346_ 145 passed、oh-my-moda-hooks --lib 255 passed）已顯示 PASS，不以「測試會失敗」作為 FAIL 理由。
- 自動檢查：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、未改 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑；docs/usage.md:4880 的 `private-key` 字樣非本 PR 所引入（diff 區間為 3899～3955，屬既有內容）。
- 合併衝突：合併單記載僅 `main.rs` 衝突並已採 main 版，本 diff 不改動任務原始邏輯，與 main 可合併（merge-guard 通過）。

**備註：**
- `denied_instead_of_prompting` 對 `NeedsPrompt` 與 `AutoAsk`/`ClassifierFailed` 的拒絕訊息格式略有不同，僅文面差異，不影響判定。
- `none` 模式下 hook 無決策時經 `ask_user` → `answer_always_ask_with` 拒絕，訊息為 `NONE_DENIED_MESSAGE`；因先被 `prompts == Deny` 攔截，互動終端也不會誤開詢問畫面。
- 審查結果以合併單所引 GitHub Run 為據；本 tab 僅執行靜態審查，未自行執行 `cargo test`。
