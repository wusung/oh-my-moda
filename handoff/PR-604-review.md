**Task ID:** PR-604-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-112 的 PR #604（swe 分支 `D-112-swe-20262215`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bbc3eca4b957de7112b5430630c5b11663ac761b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-604/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-112 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-112-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-604/PR.diff | 558／53 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-604/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-604/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bbc3eca4b957de7112b5430630c5b11663ac761b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-604-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bbc3eca4b957de7112b5430630c5b11663ac761b
**Review：** PASS

摘要：已讀完整 diff，並對照 REQ-004 FR-004-06／AC-004-05、派工單裁決與 worktree 原始碼。只做靜態審查，未執行測試；測試數字為 swe 自述，以 CI 為準。

AC-004-05 (a)～(d) 各有對應測試。預設值查表為 PreToolUse／Stop 600 秒、Interrupt 30 秒，`timeout` 欄位優先；不合法值只忽略該欄位並警告，不影響其餘設定載入。逾時與 future 被丟棄兩條路徑都會對 hook 群組送 SIGKILL，正常結束則不送。CLI 的 `-p` 與互動模式 turn 都經 `run_agent_turn`，Ctrl+C 有接管；Interrupt hook 期間再收到訊號時，先終止 hook、還原處置再重送，與 MCP 子程序的訊號處理相容。

`scripts/module-baseline.json` 只把 `settings.rs` 由 1348 下修為 1328，屬派工單裁決 2 要求；`docs/usage.md` 與 `docs/notes/swe/D-112.md` 也在任務範圍內。未見無關改動。

不阻擋合併的觀察：hook 改在獨立 session 後，關閉終端機（SIGHUP）不再直接送達 hook，而 `SignalTrap` 只接管 SIGINT／SIGTERM；此時 ommd 結束，執行中的 hook 可能殘留到自行結束，且不受逾時限制。派工單只要求逾時與 Ctrl+C，建議另開任務評估。REQ-145、REQ-185 仍提到已移除的 `HOOK_TIMEOUT`，需由 SA 更新文字（swe 已在派工單回報）。
