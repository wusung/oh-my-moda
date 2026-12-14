**Task ID:** PR-117-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-217 的 PR #117（swe 分支 `SA-217-swe-20261315`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 69f3bad888b6a829263ac47b4df527a08c16cb6b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-217 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/PR.diff | 169／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-117/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `69f3bad888b6a829263ac47b4df527a08c16cb6b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-117-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 69f3bad888b6a829263ac47b4df527a08c16cb6b
**Review：** PASS

SA-217（PR #117，head 69f3bad888b6a829263ac47b4df527a08c16cb6b）審查通過。`agent-prompt` 子命令以位置參數 `<agent> <prompt>` 接受代理名稱或標籤，`resolve_agent` 依序做精確比對、不分大小寫精確比對、不分大小寫子字串標籤比對（須唯一）；不存在代理時 stderr 印錯誤並 `exit(1)`；回應經拋棄式 `Agent::forward_subagent` 取得且僅列印，不寫入主會話歷史；兩處編譯錯誤（`AgentType` 匯入、owned item collect 進 `Vec<&AgentType>`）已修正，單元測試補全 `resolve_agent` 與 `filter_by_label` 覆蓋；`docs/notes/swe/SA-217.md` 僅為 swe 筆記，不參與編譯。自動檢查確認無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源類/策略路徑、無憑證。REQ-217 AC-217-01～04 於代碼層級符合；AC-217-05（`cargo test --workspace` 全綠）以作者本機結果與 CI 最終判定為準。
