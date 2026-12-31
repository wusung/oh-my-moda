**Task ID:** PR-1093-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-394 的 PR #1093（swe 分支 `SA-394-swe-20262766`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f84865252799e4895abea76c5bd71294272e06e8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-394 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-394-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/PR.diff | 232／57 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f84865252799e4895abea76c5bd71294272e06e8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1093-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head:** f84865252799e4895abea76c5bd71294272e06e8
**Review:** PASS

審查 SA-394（PR #1093，head f84865252799e4895abea76c5bd71294272e06e8），全部 11 個檔（232 新增／57 刪除）與 docs/coordination/.review/PR-1093/PR.diff 已逐行讀完，REQ-332 已 Grep 並 Read 驗收條件。判定如下：

符合 REQ-332 第 4a 批 `hooks`（H1～H4、AC-332-20～22）：
- `oh-my-moda-agent/.../subagent/agent_hooks.rs`：不再過濾/捨棄 `Stop`，移除「hooks.Stop 目前不會執行」警告，所有事件（含 `Stop`）都保留，是否執行由呼叫端依事件判斷。
- `oh-my-moda-hooks/.../hook.rs` `matching_hooks`：`SubagentStop` 事件會比對代理定義的 `Stop` 群組，並以 SubagentStop 執行；設定檔的 `Stop` 不參與此對映，子代理結束不執行。
- `matcher::applies("Stop", …)` 命中非工具事件的 `true` 分支，所以代理的 `Stop` 行為上不看 matcher，與 PR 說明「不看 `matcher`」一致；`--agent` 主會話維持 `Stop` 且輸入無 `agent_id`。
- `disableAllHooks`、`allowManagedHooksOnly`、資料夾信任（H5/H6）適用；連續擋下上限與主會話 `Stop` 相同（8 次）。

測試改動符合任務說明：刪除 `sa392_stop_hooks_only_warn`，新增 `sa394_agent_stop_hook.rs` 10 項測試（以 `SubagentStop` 執行、exit 2 讓子代理繼續且原因只給子代理、連續 8 次上限、另一代理不執行、`--agent` 主會話維持 `Stop`、策略關閉、信任資料夾、`--agents`）；`sa346_subagent_stop.rs` 的 `record_then` 提昇為 `pub(crate)` 供複用；`sa392_agent_hooks.rs` 的 `CONTENT`/`work`/`hooks_json` 提昇為 `pub(crate)`。CI 記錄：sa394_ 10/10、sa392_ 11/11、sa346_ 115/115、d202_ 26/26、oh-my-moda-hooks 215/215、oh-my-moda-agent 1646/1646 通過（本審查唯讀，未獨立重建 CI，以 PR 記錄結果與 diff 內容一致性判定）。

文件同步更新：docs/usage.md 的 `Stop` 行為說明與不相容變更註記；新增 docs/notes/swe/SA-394.md 筆記。

無 scripts/hooks/.claude/.github/AGENTS.md 改動、無備份/暫存檔、無巢狀重複目錄、無合併衝突標記、無憑證；所有 .rs 變更在 crates/ 下，可編譯。

**備註：**
- `hook.rs` 註解寫「matcher 依寫下的事件判斷，`Stop` 不看 matcher」，實作把 `group_event="Stop"` 傳入 `matcher::applies`；因 `Stop` 非工具事件亦非 `SubagentStop`，`matcher.rs` 回傳 `true`，行為上等同不看 matcher，與新增單元測試（`matcher: Read` 的 `Stop` 可被 `SubagentStop` 比對）一致；僅為註解與代碼略有出入，不影響行為，不列為 FAIL。
- `mcp_servers/tests.rs` `gate_returns_hook_warnings` 改為手動 push `"warning: HOOK-394"` 斷言，原 `Stop` 警告測試已由 sa394 整合測試覆蓋；測試寫法略嫌人工，不影響判定。
