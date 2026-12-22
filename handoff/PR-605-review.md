**Task ID:** PR-605-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-305 的 PR #605（swe 分支 `SA-305-swe-20262211`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ea891abed665959e60ab59fb6c1b16cd1110b46d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-605/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-305 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-605/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-605/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-605/PR.part-02.diff | 1737／861 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-605/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-605/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ea891abed665959e60ab59fb6c1b16cd1110b46d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-605-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ea891abed665959e60ab59fb6c1b16cd1110b46d
**Review：** PASS

摘要（靜態審查；本 tab 無法執行測試，測試結果以 CI 為準）：三份 diff、REQ-287 與交接單裁決已全部讀完，並對照 worktree 的呼叫端。AC-287-01～12 各有對應測試，實作與 FR-287-01～11、OQ-2、OQ-3 裁決一致；AC-287-13（真實模型）留給 qa。

已核對的重點：分頁有重複 cursor 防護且整體受 MCP_TIMEOUT 限制；同名工具全部不註冊；list_changed 先清旗標再取清單，不會漏掉取清單期間的新通知，失敗時保留原清單；每輪重新套用工具清單時仍會濾掉 deny 的工具；allow 必須錨定 server 且不可帶括號，deny／ask 正規化後比對；每個 server 各自一把鎖，可平行啟動且各只啟動一次。

範圍：scripts/module-baseline.json 只移除 register_effective_tools 一列（該函式已縮短），屬合理下修；docs/notes/swe/SA-305.md 為任務筆記。未發現備份檔、憑證、巢狀目錄或無關改動。刪除的三個 agent 測試檔，仍適用的情境已併入 mcp_session_test.rs。

不阻擋合併的觀察：PR 說明寫「--restricted 的 allowedCommands 現在也套用到個別工具」，實際只在互動模式與 plugin 命令成立；-p 路徑（commands/default.rs:144）傳入的 restricted 固定為 false。這是 main 既有行為，本 PR 未改動該行，如需 -p 也生效請另開任務。
