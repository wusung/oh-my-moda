**Task ID:** PR-577-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-305 的 PR #577（swe 分支 `SA-305-swe-20262147`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7636521c096f7bb7572c8db0e212ecbe852611f0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-305 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/PR.diff | 475／173 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-577/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7636521c096f7bb7572c8db0e212ecbe852611f0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-577-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7636521c096f7bb7572c8db0e212ecbe852611f0
**Review：** PASS

判定摘要：PR #577（SA-305-swe-20262147，head 7636521c096f7bb7572c8db0e212ecbe852611f0）之全部資料已逐項覆閱（checks.md、files.txt、SA-305-merge-platform.md 與完整 PR.diff；REQ-073／REQ-173／REQ-248 已對照需求文件）。實作符合 SA-305 驗收意圖：`Tool::name()`/`description()` 改為回傳 `String`，所有工具實作、單元測試與 skills 已同步更新；新增 `McpServerTool` 與 `McpTool::individual_tools()`，逐伺服器呼叫 `tools/list` 並以 `mcp__<server>__<tool>` 註冊個別工具（上限 64，伺服器啟動或清單失敗者不註冊並記錄伺服器名稱與原因）；保留通用 `mcp` 工具供 SA-272 參數級規則使用；新增 `register_mcp_tools()` 並接入 interactive、default（print）、plugin/run 三個進入點，`register_effective_tools` 內「mcp」分支改為空白以避免重複註冊。`loop_.rs` 將 Bash 前置拒絕（denyRead 軟檢查、sandbox 寫入／網路／excludedCommands、系統破壞指令）移入 `safety_gate::bash_pre_deny_checks()`，語義與執行順序不變（仍在 apply_gate/decide 之前，REQ-073／REQ-248／REQ-173 行為保留）；`mod mcp_permission` 改為非 `#[cfg(test)]` 宣告，新增 `mcp_rule_decision()` 供 accepted_program_gate 的 mcp/mcp__ 路徑使用（SA-117／SA-272／FR-266 參數級規則不退步）。新增 mcp_individual_tools_test.rs 涵蓋個別工具暴露、呼叫路由至正確伺服器、失敗伺服器不註冊、命名上限。

與任務無關的改動、scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外非編譯 .rs、憑證：無。

本地驗證（2026-12-22，worktree，由 push 方自行實測）：cargo check --workspace 與 --tests exit 0；cargo test --workspace --no-fail-fast 僅剩預先存在的 6 個 auth::resolve_auth_source_* 與 OMMD_AUTH_TOKEN 失敗，本分支未異動 auth 相關檔；module_lint --base 合併基準 MODULE-LINT OK 508；git merge-tree main HEAD exit 0、無衝突。前述兩次 review agent FAIL（f75f9095f plugin 遺漏 register_mcp_tools；58035ed6e module_lint 行數超標；f75f9095f mcp_permission 編譯誤判）在本頭已分別修正並複查通過。

不阻塞合併的觀察（非缺陷，不列為 FAIL 條目）：
觀察一：swe 筆記同一任務出現兩處（docs/notes/swe/SA-305.md 與 oh-my-moda/docs/notes/swe/SA-305.md），內容不衝突，僅屬文件重複，不影響建置；建議後續任務釐清是否保留一處。
觀察二：其他 CLI 進入點（plugin 子命令、session、subagent、agent_prompt）仍只註冊通用 `mcp` 工具，未擴展 `mcp__<server>__<tool>`；屬既有行為並非本 PR 回退，建議留給後續任務續補。
