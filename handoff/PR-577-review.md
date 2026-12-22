**Task ID:** PR-577-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-305 的 PR #577（swe 分支 `SA-305-swe-20262147`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f75f9095ff24246157bc41ca6f691d4d23a4585d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-305 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/PR.diff | 467／173 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f75f9095ff24246157bc41ca6f691d4d23a4585d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-577-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f75f9095ff24246157bc41ca6f691d4d23a4585d
**Review：** FAIL

- SA-305｜實作缺陷｜loop_.rs 非測試程式碼在 permission_gate 呼叫 `mcp_permission::mcp_rule_decision(...)`（mcp / `mcp__<server>__<tool>` 參數級規則決策），但 `mod mcp_permission;` 的唯一宣告在 main 中即位於 `#[cfg(test)]`（loop_.rs:1171），並被本 PR 移除（PR.diff:101-102），未補回非測試模組宣告。非測試建置會找不到 `mcp_permission` 模組，`cargo check` 編譯失敗，與自行宣稱「cargo check --workspace --tests：通過（exit 0）」不符；必須在 loop_.rs 以非 `#[cfg(test)]` 方式宣告 `mod mcp_permission;`（或將 `mcp_rule_decision` 移至常編譯模組），再以 cargo check / cargo test / module_lint 重驗後，才能以 pr-merge.sh 合入。

先前兩次審查失敗已修正：plugin/mod.rs 已透過 build_plugin_agent 配套呼叫 register_mcp_tools；run 函式已拆為 build_plugin_agent 輔助函式，module_lint 行數超標已解決。REQ-287 仍為草案，「工具名正規化（FR-287-02／AC-287-03）」與「deny/allow 規則從模型語境移除工具（FR-287-09／AC-287-07~09）」未由本 PR 覆蓋，建議併同修正或與 Lead/PM 釐清，非本次編譯阻塞點。
