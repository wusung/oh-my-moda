**Task ID:** PR-79-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-248 的 PR #79（swe 分支 `SA-248-swe-20261252`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 30b798891f035071410153457d9c2f04329a6a92
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-79/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-248 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-248-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-79/PR.diff | 96／78 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-79/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-79/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `30b798891f035071410153457d9c2f04329a6a92`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-79-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 30b798891f035071410153457d9c2f04329a6a92
**Review：** PASS

SA-248（PR #79，head 30b798891f035071410153457d9c2f04329a6a92）單一提交，5 個檔 +96/-78，全在 oh-my-moda/crates/oh-my-moda-agent/ 內，與交接單所列一致。REQ-237（草案）三塊內容皆已落實於 core_system_prompt()：身分與語氣（ommd 定位、簡潔直接專業、無客套與情感化表達）、回應長度與格式（預設簡潔、完整技術細節僅於使用者明確要求時給與、安全/錯誤資訊完整輸出）、主動性界限（例行決策自行處理、刪除資料或變更共用/生產系統前須先發出確認並等待使用者回應、與 Manual/Auto/BypassPermissions 權限模式正交且不因權限模式略過）。lib.rs 已以字母序註冊 core_system_prompt 模組；agent.rs 以 core_system_prompt() 作為每個會話系統訊息的基礎並始終前置，移除了舊的 inline base prompt；agent/tests.rs 與新增 core_system_prompt/tests.rs 的斷言已對應三塊內容。自動檢查無異常：無 crates/ 外 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源/策略面路徑、無憑證。

注意（不阻斷合併）：(1) 審查用 PR.diff 的 agent.rs 區塊在 `if joined.trim().is_empty() {` 處截斷，未顯示收尾；已對 worktree 實際程式碼逐行核對，收尾為正確的 `None` / `Some(joined)` / `};`，非程式缺陷。(2) REQ-237 狀態為草案，OQ-1（「變更共用/生產系統」範圍定義）與 OQ-2（非互動模式下確認的預設行為）尚待裁決；本 PR 僅將確認政策寫入系統提示詞文字，未做運行時攔截或 --print 阻塞處理，與草案狀態一致。(3) 測試函數名 `agent_run_without_system_prompt_sends_no_system_message` 與新行為（系統訊息恆包含 core prompt）不符，建議重命名，不影響判定。(4) 本機不編譯，build/test/lint/merge-guard 以 GitHub CI 最終判定。
