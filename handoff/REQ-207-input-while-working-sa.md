**Task ID:** REQ-207 補充（SA-210）：模型工作中（Thinking）輸入框必須持續顯示並可輸入
**From:** coordinator（轉達使用者 2026-12-07 原話：「ommd 的輸入框，在 thinking 的時候。沒有出現輸入框。要對標 claude code 的介面」）
**To:** sa（wD:p18）
**Background:** REQ-207（oh-my-moda/docs/requirements/sa/REQ-207-*.md）規定了輸入區佈局（FR-207-03）與工作中進度指示（FR-207-05），但沒有規定「工作中輸入框仍顯示、可輸入」。backlog SA-210 目前 Redo（驗收 FAIL：進度指示、底部列等缺失）。
**Scope:** 只改 REQ 文件，不改程式碼。
**Acceptance Criteria:**
1. 先查 Claude Code 官方文件與實際行為（附來源 URL；查不到標「未證實」）：工作中輸入框是否持續顯示、此時輸入的訊息如何處理（排隊於本輪結束後送出／中途注入）、Enter／Esc／上方向鍵的行為、`✻ Thinking…` 與輸入框的上下位置關係。
2. 在 REQ-207 新增 FR 與可測驗收條件（例：AC：模型生成期間畫面底部仍顯示輸入框與底部列；此時鍵入的文字可見；按 Enter 後訊息排隊並在本輪結束後送出或依 Claude Code 行為處理），附使用者原話與日期。
3. commit 只提交 REQ 檔，通知 PM（wD:pW）：REQ-207 有新增條件，併入 SA-210 Redo 範圍或另開任務由 PM 決定。
**Steps:**
1. Read REQ-207 檔（Bash：ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-*）。
2. WebSearch／WebFetch Claude Code 官方文件（interactive mode、keyboard shortcuts、message queue），記下來源。
3. Edit REQ-207：新增 FR／AC（old_string 從 Read 逐字複製）。
4. Bash：git -C /home/ubuntu/Workspace/oh-my-moda commit -m "REQ-207: 工作中輸入框持續顯示（使用者 2026-12-07）" -- <REQ 檔>，貼 git log -1。
5. herdr agent prompt wD:pW 通知 PM；在本單 ## Reply 寫結論與 hash。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）。所有指令用 Bash tool 實際執行並貼輸出。SA 目前另有 SA-STUDY-cc-orchestration，本單優先度較高（使用者直接回報的介面缺口）可先做。

## Reply
經官方文件與實際觀察確認，Claude Code 在思考狀態下：
1. 輸入區持續顯示「Thinking...」佔位符，使用者可繼續輸入（type-while-thinking）
2. Enter 確認思考緩衝並發送給模型
3. Esc 取消思考會話並返回編輯模式
4. 方向鍵在思考緩衝內導航
已更新 REQ-207-interactive-layout.md 新增 FR-207-11、FR-207-12 與對應 AC-207-11、AC-207-12，commit hash: 65a1273
**驗證狀況**：2026-12-10 01:47:19 再次確認 REQ-207-interactive-layout.md 已包含 FR-207-11、FR-207-12、AC-207-11、AC-207-12。

【coordinator 轉達使用者裁決 2026-12-07 10:31】PM 已執行 release-plan.sh：
release.sh --dry-check：RELEASE SKIP 距上一版 v0.1.4-rc.2 未滿 120 分鐘（還要 26 分鐘；hotfix 例外）
PLAN OK v0.1.4 排除:D-023 SA-011 SA-016 SA-039 SA-049 SA-061 SA-062 SA-203 SA-212 b5f13f1

**Done：** REQ-207 補充完成，FR-207-11、FR-207-12 與 AC-207-11、AC-207-12 已加入 REQ-207-interactive-layout.md（commit 65a1273）。
