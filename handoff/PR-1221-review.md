**Task ID:** PR-1221-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-122 的 PR #1221（swe 分支 `SA-122-swe-20263013`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e611664db4147d3b73a0b9f9c503b2925a137034
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-122 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/PR.diff | 749／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e611664db4147d3b73a0b9f9c503b2925a137034`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1221-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e611664db4147d3b73a0b9f9c503b2925a137034
**Review：** PASS

SA-122（PR #1221，head e611664db4147d3b73a0b9f9c503b2925a137034，單一 commit「SA-122: 實作 PreSkillShellCommand hook 事件」）：8 改檔（skill_shell.rs、hook_events.rs、tool_matcher.rs、hook.rs、pre_skill_shell.rs + tests.rs、timeout.rs、lib.rs），已逐項核對 REQ-113 驗收條件。PreSkillShellCommand 已從 UNSUPPORTED 遞入 SUPPORTED、列入 TOOL_EVENTS 與 EVENT_DEFAULTS（30 秒）；skill_shell 在每條內嵌指令執行前觸發 run_pre_skill_shell，deny 代入 `[not run: blocked by hook: <理由>]` 並跳過該條（技能繼續載入）、continue:false 中止該技能載入、allow/approve/無輸出照常執行、exit 1／逾時／壞 JSON／程式不存在預設放行（僅 onFailure:"block" 拒絕，理由含 `failed; blocking because onFailure is "block"`）、決策與耗時寫入除錯日誌。外掛技能 command_source 為 "plugin"，command_name 帶外掛前綴；settings 中事件名拼錯（如 PreSkillShellComand）仍由現有 is_known/similar 機制於啟動警告（AC-113-06）。未見編譯通路外的 .rs、巢狀重複目錄、備份暫存檔、衝突標記、對 scripts／hooks／.claude／.github／AGENTS.md 的改動、憑證，或與任務無關的改動。merge 平台於該 head 記錄的驗收記錄（oh-my-moda-hooks 272、oh-my-moda-agent 1756＋290 通過；hook_events 35 事件計數不變）不衝突，故不以測試為 FAIL 理由。

備註：
- 與 CC 2.1.358 實測的欄位忠實度落差（非阻塞缺陷）：invoked_by 非子代理時一律傳 "user"，Skill 工具觸發時 CC 實測為 "claude"（skill_shell.rs:80-84）；tool_use_id 用隨機 UUID 並固定 `:inner:preamble-<n>`，CC 實測為技能呼叫的實際 `<id>`（skill_shell.rs:85）；agent 欄位傳 `("", kind)`，agent_id 為空字串（skill_shell.rs:86；REQ-113-02）。
- Hook 執行失敗（exit 1、逾時、壞 JSON、程式不存在）的細節進入 PreSkillShellOutcome.failures，但 skill_content 僅讀取 .decision，細節不顯示亦不進除錯日誌（fail-open 照執行；PreToolUse 路徑會印 warning，兩者不一致）。
- hookEventName 與本事件不符時拒絕理由為空字串，代入 `[not run: blocked by hook: ]`，僅在 hook 回傳錯誤事件名時發生（FR-113-08 稱無理由時應為 `[not run: blocked by hook]`）。
