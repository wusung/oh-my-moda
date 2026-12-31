**Task ID:** PR-1082-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-331 的 PR #1082（swe 分支 `D-331-swe-20262754`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2a3bb44154251ab33e995f1cb1a64e46134f5735
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-331 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-331-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/PR.diff | 455／36 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2a3bb44154251ab33e995f1cb1a64e46134f5735`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1082-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2a3bb44154251ab33e995f1cb1a64e46134f5735
**Review：** PASS

自動檢查已過：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變動、無資源／策略路徑、無憑證；改動僅 docs/usage.md、oh-my-moda/Cargo.toml 與 oh-my-moda/crates/ 內，與 files.txt 一致。PR 記錄未引用 REQ 編號，故無需對照需求文件。CI（head 2a3bb4415）各項已通過（d293_ 2、d292_ 2、subagent 52、--lib 1641、d331_ 8、sa381_ 28、d166_ 7），不以「測試可能失敗」作 FAIL 理由。

逐項核對 D-331 驗收：
- 子代理共用父代理 SubagentManager，並重新綁定 Agent 工具：agent.rs 與 tool/agent.rs 兩處 spawn 路徑均改用 share_subagent_types，子代理能看到 .claude/agents/*.md 與 --agents 代理；d331_nested_agents 自訂代理再委派測試已涵蓋。
- 巢狀層數預設 3，CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH 調整：depth.rs 的 parse_limit/limit 接受 1 以上整數，空字串、0、負數、非數字退回預設；depth/tests.rs 已以 limit() 取代 MAX_NESTED_DEPTH，並補 parse_limit 測試。
- 上限後 Agent 工具移除：tool/agent.rs child_at_limit() 在 depth+1 >= limit 時移除子代理 Agent 工具，模型硬呼叫收未知工具錯誤而非中止行程；d331 測試驗證預設 3（第 1、2 層有 Agent、第 3 層無）、上限 1／2 行為正確。
- 堆疊擴充：新增 deep_stack.rs，每次 poll 前以 stacker::maybe_grow 確認剩餘堆疊，保留不可改 tokio::spawn 的說明；Cargo.toml 工作區已加 stacker 0.1（[dependencies]）。
- d166 巢狀模型測試改為驗證第二層實際執行且沿用模型；sa381_agent_files 新增 run_env 提供隔離環境變數。
- docs/usage.md 補 D-331 版本說明，與實作一致。

未發現可重現的缺陷、未達成驗收條件、資料遺失或安全問題；CI 必要規範未違反。

備註：
- slash_commands 與 agent.rs handle_slash_command 的 temp_agent 仍沿用舊樣式（Agent::new 後才替換 subagent_manager，Agent 工具綁定不更新），屬既存路徑、非 D-331 變更範圍，未因本 PR 退化。
- parse_limit(Some("3")) 等於 DEFAULT_LIMIT 因預設本身為 3，斜等但通過，非缺陷。
