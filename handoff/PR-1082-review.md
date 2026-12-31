**Task ID:** PR-1082-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-331 的 PR #1082（swe 分支 `D-331-swe-20262754`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 42025e2a4bb78d2ff0884fdcf9c68a3497bbc1d0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-331 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-331-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/PR.diff | 447／34 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1082/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `42025e2a4bb78d2ff0884fdcf9c68a3497bbc1d0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1082-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 42025e2a4bb78d2ff0884fdcf9c68a3497bbc1d0
**Review：** PASS

**摘要：** D-331（PR #1082，head 42025e2a4bb78d2ff0884fdcf9c68a3497bbc1d0）共 14 檔、447 新增／34 刪除，全部屬任務範圍，並與合併單驗收條件一致：
- 子代理與主會話共用同一份 `SubagentManager`，並重新綁定 `Agent` 工具（`share_subagent_types`：agent.rs:47、tool/agent.rs:138、shared_types.rs:14-31），子代理可再委派 `.claude/agents/*.md` 與 `--agents` 登記的自訂代理。
- 子代理中 `tools: Agent(名稱)` / `task(...)` 括弧清單視為 `Agent`，其餘項目原樣保留；`disallowedTools` 不變（tool_filter.rs:60-66，`without_agent_types`：tool_filter.rs:85-99；主會話不改）。
- 巢狀上限預設 3，由 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 調整；空字串、`0`、負數、非數字退回預設（depth.rs:229-268）；到達上限時 `at_limit()` 拒絕 spawn（tool/agent.rs:125-131），子代理 `Agent` 工具被移除（tool/agent.rs:147-149，`child_at_limit`：depth.rs:260-268）。
- 子代理在父執行緒堆疊上以 stacker 每次 poll 前確認並擴充堆疊，未改用 `tokio::spawn`（deep_stack.rs:1-198）。
- 依賴：oh-my-moda/Cargo.toml 與 oh-my-moda-agent/Cargo.toml 增補 `stacker = "0.1"`；docs/usage.md 增加 D-331 版本說明（v0.12.0 起，尚未出版）。

自動檢查（files.txt、checks.md）：無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略面路徑、無憑證。CI 在此 head 已顯示 d293_ 2、d292_ 2、subagent 52、--lib 1636、d331_ 8、sa381_ 28 項通過，故不以「測試會失敗」列為 FAIL 理由。

**備註：**
- PR.diff「commit」段落僅列出 4 個較早的 commit，未列 head 42025e2a4bb78d2ff0884fdcf9c68a3497bbc1d0 本身，屬說明檔列舉不全，不影響此 diff 判定。
