**Task ID:** PR-438-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-037 的 PR #438（swe 分支 `D-037-swe-20261900`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c2e17bc14a4156fec4f37ea7eafd87747613831c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-438/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-037 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-037-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-438/PR.diff | 189／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-438/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-438/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c2e17bc14a4156fec4f37ea7eafd87747613831c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-438-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c2e17bc14a4156fec4f37ea7eafd87747613831c
**Review：** PASS

D-037 改動對準根因：AgentTool 原本自建 ModaModel（打 /chat/completions、model 固定 "moda"），解析不到 Anthropic 回應，tool_use 被吞，subagent 以空 output 結束。修正後 Agent::run 建 loop 前經 model_shared_with_subagents 把父 agent 當下 model 同步給 Agent 工具（set_model），subagent 改用同一 model，因此走同一條 AgenticLoop（權限判定、denyInsteadOfPrompting、PreToolUse hook）。預設 fallback 改為依 settings 建 AnthropicModel，與 classifier／device_code_flow 寫法一致；model_endpoint_or_default／model_api_key／model_name 與 Tool::as_any 都已存在。agent.rs 只改一行，新邏輯放新檔 parent_model.rs，符合範圍第 4 點。新增測試對應範圍第 3 點 (a)（write 執行、第 2 次請求帶 tool_result、主回合續行）與 (b)（denyInsteadOfPrompting=true 時檔案未建立、拒絕結果送回 subagent、回合續行，AC-128-02）；測試以 OnceLock 共用沙盒並用鎖讓兩個案例依序執行，不會互相干擾。沒有刪除既有行為、沒有無關改動、沒改 scripts／hooks、沒有憑證或暫存檔。非阻擋備註：(1) fallback 的 default_model 沒有 CLI build_model 的 setup-token 備援，但正常路徑都會被父 agent 同步覆寫，影響有限；(2) Agent 工具的 model 參數（sonnet／opus…）原本就只做驗證、沒套用到 subagent，main 上就是這樣，不屬本單範圍；(3) 真實模型重現未實測（環境沒有憑證），已在 PR 說明中寫明。
