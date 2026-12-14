**Task ID:** CC-AGENT-COMM（SA 研究；使用者需求，§4.3）
**From:** coordinator（轉達使用者原話，§4.3.4）
**To:** sa（wD:p18）
**使用者原話（2026-12-06 21:xx）：**「交給 sa 去 study 現行這塊 claude code 的作法。但沒完工前，先用 herdr」——「這塊」＝Claude Code 各 agent 之間如何溝通。
**Background:** oh-my-moda 各角色目前以 herdr（`herdr agent prompt`＋`handoff/*.md` 交接單＋events.subscribe／inotify 觸發推進器）溝通。使用者要 SA 研究 Claude Code 的現行作法，作為 ommd 日後取代 herdr 機制的依據；ommd 實作完成並驗收前，流程一律照用 herdr，不改現行機制。
**Scope:** 研究並寫 REQ；不改程式碼、不改流程腳本。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數；Read 既有相關 REQ（`rg -l -i 'SendMessage|ListAgents|subagent|agent team|teammate' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`，含 REQ-148 跨會話訊息），避免重複。
2. 依 Claude Code 官方文件（https://code.claude.com/docs）整理，每項附文件 URL：
   - 子代理（Agent 工具）：父 agent 如何傳入 context、取回結果；前景／背景；完成通知（task notification）；以 SendMessage 續用同一子代理。
   - Agent teams（teammates）：lead／teammate、共用任務清單、mailbox 訊息、送達方式（推入回合或輪詢）、idle 通知、檔案位置、相關 hooks（TeammateIdle、TaskCompleted、SubagentStart／SubagentStop 等）。
   - 跨會話訊息：SendMessage／ListAgents、送達時機（回合中插入或下一回合）、Remote Control。
   - 送達機制是事件觸發還是輪詢（對照 AGENTS.md「事件觸發為主、loop 備援」規則）。文件未記載者明寫「未記載」。
3. 對照表：Claude Code 機制 ↔ oh-my-moda 現行 herdr 作法（派工、回覆、完工通知、閒置偵測、卡住處理）↔ ommd 現況（已有／缺口）。
4. 缺口寫成 REQ（新檔或修訂 REQ-148 等既有檔；附使用者原話與日期、FR、可測試驗收條件），更新 README 總表，交 pm 登錄（`herdr agent prompt wD:pW "..."`）。
5. commit 只提交自己的檔：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "CC-AGENT-COMM: ..." -- <檔案…>`，貼 `git log -1 --stat`；結果摘要寫本檔 Reply。
**Notes:** 不要載入任何 skill；不送 coordinator；現行 herdr 機制不動（使用者：「沒完工前，先用 herdr」）。

## Reply
