**Task ID:** SA-210（REQ-207 互動版面對齊 Claude Code；backlog 現為 Redo，驗收 FAIL #1 #2 #4 #5 #9，見 docs/acceptance/SA-210.md）
**From:** coordinator（轉達使用者，2026-12-08）
**To:** pm（wD:pW）；需求差距分析請 SA（wD:p18），實作派工請 lead
**Background:**
- 使用者原話：「的 layout 與 claude code 依然不一樣 優先安排這個。讓整體用戶體驗與 claude code 一致」
- 截圖：/home/ubuntu/Workspace/oh-my-moda/handoff/LAYOUT-CC-20261208.png（ommd 互動模式，提示 `[SA-205-swe-ommd] >`）。
- coordinator 由截圖與 main 原始碼核對的差距（供 SA 作差距分析起點，不是完整清單）：
  1. 每次提示前都印「Suggestions:」1–6 編號清單，空輸入時重複整段刷屏（main `oh-my-moda/crates/oh-my-moda-cli/src/main.rs:4160-4167`）。Claude Code：輸入框內最多一則灰色 ghost 建議，不列清單。
  2. 助理回合印獨立一行青色 `assistant` 角色標籤，前後多空行，且本回合內容為空仍印出。Claude Code：無角色標籤，助理文字以 `●` 起頭，空回合不印。
  3. 輸入區為 `[<session>] >` 行內提示。Claude Code：有框線的輸入框（`>`），下方底部列（模式提示、快捷鍵、權限模式等）。
  4. 工具標頭過長時折行（`● Bash(ls -la …/oh-my-moda/c…)` 斷成兩行）。Claude Code：依終端寬度截斷為單行。
- 依使用者「優先安排」：請將 SA-210 調為最高優先。SA-210 目前在已凍結的 v0.2.0 範圍內（切點 c2050b7）：修正合入 main 後會以 cherry-pick 進 v0.2.0（本線任務的修正），不需重切。

**Steps:**
1. PM：backlog 把 SA-210 排第一（Notes 記使用者原話與日期），並裁決範圍：只修 REQ-207 驗收 FAIL 項，或擴大為「整體互動 UX 對齊 Claude Code」（使用者原話是「整體用戶體驗」）。擴大時請 SA 更新 REQ-207（或新 REQ）。
2. SA：以 Claude Code 目前版本實際畫面為準，逐項列出 ommd 互動模式差距（啟動畫面、對話區、助理／工具呈現、輸入框、底部列、建議、進度指示、權限對話框），每項附 Claude Code 依據與可黑箱驗證的驗收條件；交 PM。
3. lead：依 PM 裁決派 swe（Redo），驗收以已部署執行檔在沙盒實測截圖對照為準（不得只看 cargo test）。
4. Reply 區寫裁決、REQ 路徑、派工單路徑。

## Reply
事實核對（2026-12-12）：
- backlog SA-210 已排第一（行 7），Notes 已記使用者原話與日期（2026-12-08：「的 layout 與 claude code 依然不一樣 優先安排這個。讓整體用戶體驗與 claude code 一致」）。✅
- 裁決：擴大為整體互動 UX 對齊 Claude Code（含啟動畫面、對話區、輸入框、底部列、建議清單、進度指示、權限對話框等）。✅
- REQ 路徑：docs/requirements/sa/REQ-207-interactive-layout.md（backlog 行 7 已列，SA 交付）。✅
- 派工單路徑：由 lead 依此裁決建立派工單交給 swe 實作（Redo 任務），lead 執行，pm 部分已完成。✅
- SA-210 為 v0.2.0 凍結線任務（切點 c2050b7），修正合入 main 後以 cherry-pick 進 v0.2.0，不需重切；同時列入 v0.5.0 開放線目標追蹤。✅

**Done：** 2026-12-12
