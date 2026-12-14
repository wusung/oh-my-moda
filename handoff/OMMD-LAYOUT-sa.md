**Task ID:** OMMD-LAYOUT（REQ 由 SA 編號）
**From:** coordinator（轉達使用者 2026-12-06：「ommd 畫面的 layout 有在 backlog 嗎」→ 確認後「好，轉給 SA 寫 REQ」）
**To:** sa（wD:p18）
**Background:** backlog 已有零散的畫面項目，但沒有「ommd 互動模式整體畫面版面對齊 Claude Code」：
- 已有：SA-200 工具呼叫／結果呈現（Pending，swe-1083 已交合併單）、D-023 輸出難以閱讀（Pending）、SA-154 換行與角色標記（Done）、D-018 打字回顯（Done）、SA-096 Status line（Pending）、SA-163 螢幕閱讀器模式（Pending）。
- 缺口（coordinator 對照 Claude Code 畫面初步列出，請 SA 以 Claude Code 實際行為為準補全或修正）：
  1. 底部有邊框的輸入框，與輸入框下方提示列（權限模式 `⏵⏵ … (shift+tab to cycle)`、`esc to interrupt`、背景 agent 數等）。
  2. 工作中 spinner 與計時／token 計數（例：`✻ Thinking… (2m 5s · ↓ 2.1k tokens)`），完成後的耗時摘要。
  3. 啟動歡迎畫面；對話區／輸入區／底部列的版面分區與捲動行為。
  4. ommd 目前每輪回答後都重印 Suggestions 清單（監控 pane 與 qa 觀察；見 /home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md），應對照 Claude Code 的提示建議行為。
**Scope:** 寫一份 REQ（功能描述、FR、NFR、可測試驗收條件、來源＝使用者原話與日期、Claude Code 對照）。與 SA-200／D-023／SA-096 重疊的部分只引用、不重寫；在 REQ 註明相依關係。
**Acceptance Criteria:**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-NNN-*.md` 已 commit 到 main，README 總表補一行。
- 驗收條件可在沙盒以已部署 ommd 實測（qa 執行驗收用）。
- 已交 PM 登錄 backlog（Source=user）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. `ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ | sort -V | tail -3` 取下一個 REQ 編號；Read REQ-200 與 backlog 中 D-023、SA-096 的列，確認重疊範圍。
3. 對照 Claude Code 實際畫面（`claude --help`、官方文件、實際互動畫面）寫 REQ。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add <REQ 檔> && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA: REQ-NNN ommd 互動畫面版面" -- <REQ 檔> oh-my-moda/docs/requirements/sa/README.md`，貼 `git log -1 --oneline`。
5. 依 §4.2 A 通知 PM 登錄：`herdr agent prompt wD:pW "<REQ 檔絕對路徑> 已完成（使用者需求：ommd 畫面版面對齊 Claude Code），請登錄 backlog（Source=user）並排序"`，貼回傳 JSON。
**Notes:** 不要載入任何 skill；不寫程式；不送 coordinator。
