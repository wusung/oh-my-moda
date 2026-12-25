**Task ID:** PR-816-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-102 的 PR #816（swe 分支 `D-102-swe-20262433`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** acbef5fd18f3072b31a2be270b7ecb5931bfc32c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-102 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-102-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/PR.diff | 123／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-816/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `acbef5fd18f3072b31a2be270b7ecb5931bfc32c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-816-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** acbef5fd18f3072b31a2be270b7ecb5931bfc32c
**Review：** FAIL
- D-102｜實作缺陷｜安全問題：遠端控制可繞過限制執行本機技能腳本。狀態：`skills.paths` 內有腳本型技能 `deploy`，已通過認證的遠端用戶端送 `/deploy x`。結果：腳本在本機以參數 `x` 執行、輸出回傳遠端（main 上回 `Unknown command: /deploy`）。路徑：`oh-my-moda/crates/oh-my-moda-cli/src/remote_control/slash.rs:14-18` 對判定表外名稱不拒絕 → `remote_control.rs:188-193` 呼叫 `handle_command` → `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:213,219-224` 新增的 `_ =>` 分支執行技能。違反同檔 `slash.rs:3-5` 明定的限制（`/run`、`/skill` 會在本機執行程式故不放行、新增指令預設不放行）與 REQ-047 FR-047-05（遠端會話無工具）。修正方向：遠端路徑一律不得解析頂層技能（例：`refusal` 對判定表外名稱回 `Unknown command`，或把 `handle_command` 的技能執行移出遠端可達路徑），並補遠端測試：頂層 `/<腳本技能>` 不執行。

互動模式主路徑已核對：`interactive.rs:386-401` 把技能內文交給 `goal_loop::run_turn`，判定表內命令與不存在名稱不受影響。本次未執行任何測試（只讀 review），以上缺陷為讀碼追蹤結果。

**備註：**
- `top_level_skill_prompt` 對 prompt-only 技能丟棄參數（`/qadir 處理 a.txt` 只送內文，`skills.rs:270-276`）；`/skill <名稱>` 行為相同。`$ARGUMENTS` 展開（REQ-296 FR-296-04／REQ-291）不在本次退回範圍。
- 腳本型技能的 stdout 與失敗訊息 `Skill '<名稱>' failed: …`（`slash_commands.rs:763-766`）會當作使用者訊息送進模型，本機畫面不直接顯示錯誤。建議失敗時只在本機印出、不送模型。
- 頂層路徑未檢查 `skillOverrides: off` 與 `user-invocable: false`（REQ-296）；`/skill <名稱>` 路徑的現況相同。
- 判定表內但 `handle_slash_command` 沒有對應 arm 的名稱（例：互動模式 `/recap foo`）也落入 `_ =>`，有同名技能時會執行該技能，與函式註解「不在判定表內」不符。
- 測試只斷言 `top_level_skill_prompt` 回傳值，未斷言模型請求含技能內文；由 qa 重跑 D-102 #1～#3 補足。
