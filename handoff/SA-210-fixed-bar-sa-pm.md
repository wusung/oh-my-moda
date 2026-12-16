**Task ID:** SA-210-fixed-bar
**From:** coordinator（轉達使用者 2026-12-16 原話與截圖）
**To:** sa（步驟 1～4）→ pm（步驟 5～6）
**Assignee:** sa wD:p18、pm wD:pW
**Background:**
- 使用者 2026-12-16 原話：「少了這個固定 bar。有規畫嗎？」接著指示：「要的。這個都不要再反問我問題。資料不足看直接拿我給的，或是網路上查資訊 自行補充到可以開工」。
- 截圖：/home/ubuntu/Workspace/oh-my-moda/docs/evidence/SA-210-cc-fixed-bar-20261216.png。左 pane 是 ommd（D-024-swe-ommd），右 pane 是 Claude Code。紅框圈的是 Claude Code 固定在畫面底部的輸入區。
- 截圖中 Claude Code 底部由上到下（事實，照截圖逐字）：
  1. 工作中進度列：`· Caramelizing… (9s · ↓ 89 tokens · thought for 1s)`，位於輸入框上方。
  2. 一條橫跨整個寬度的分隔線 `────`。
  3. 輸入列：提示符 `❯ ` 加游標。
  4. 一條橫跨整個寬度的分隔線 `────`。
  5. 狀態列（statusLine）：`~/Workspace/oh-my-moda  main  nim/nemotron-3.5-super-120b  ctx[▮▮…]`（cwd、git 分支、模型、context 用量條）。
  6. 模式列：`⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt · …`。
  - 對話、工具輸出（`● Bash(...)`、`⎿ …`）在上方往上捲，底部這 6 列不動。模型工作中（Running scheduled task、Thinking）輸入列仍在、可輸入。
- 截圖中 ommd 的情況：沒有固定的底部區，工具輸出直接往下印；有獨立的 `assistant` 角色標籤行（違反 FR-207-07）。
- 規劃現況：SA-210（REQ-207 互動佈局）在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 是 **Redo**（12-09 PM 判定 FAIL），之後一週沒有再派工。/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-210.md 的第 3、8、9、11 條（輸入框、捲動、提示符、工作中可輸入）都是 ⏭，從沒實測過。
- REQ 缺口：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md 只寫「輸入區在底部、有方框」，沒有寫「底部區固定、對話在上方捲動」，也沒有寫分隔線、提示符 `❯`、狀態列、模式列的版面。驗收只用 `printf | ommd` 管道輸出，看不出版面是否固定。

**Scope:**
- sa：補 REQ-207 的固定底部區需求與驗收條件。資料以截圖為準；截圖看不到的細節（終端縮放、多行輸入、極小終端、statusLine 沒設定時）自行查 Claude Code 官方文件（https://code.claude.com/docs/en/statusline 、https://code.claude.com/docs/en/interactive-mode 等）或實機觀察本機 `claude` 補齊。**不回頭問使用者**：資料不足就用截圖加查到的資料決定，並在 REQ 註明來源。
- pm：SA 完成後把 SA-210 Redo 排到 Pending 最前面（High），交 lead 派 moda swe。**不回頭問使用者**；排序理由寫在 Reply。
- 不改程式碼，不改其他 REQ 的既有條目。

**Acceptance Criteria:**
1. REQ-207 新增 FR 與 AC，至少涵蓋：
   - 底部區固定：進度列、上分隔線、輸入列（`❯ `）、下分隔線、狀態列、模式列。對話與工具輸出只在上方區域捲動，不會被印到底部區下方。
   - 模型工作中、工具執行中，底部區持續顯示，輸入列可輸入（與 FR-207-11 合併或交叉引用）。
   - 終端縮放（SIGWINCH）後底部區重繪、分隔線寬度跟著終端寬度。
   - 多行輸入時輸入列往上長高，底部區其他列位置不變。
   - 不印獨立的 `assistant` 行（重申 FR-207-07）。
   - 狀態列內容與 REQ-076（SA-096 statusline）的關係：沒設定 statusLine 時的預設顯示照 Claude Code。
2. 驗收方法改成 pty 實測：固定終端大小（例：120x40）啟動已部署的 ommd，送一個會產生多個工具呼叫的提示，在工作中與完成後各擷取一次畫面（例：`script(1)`／`tmux capture-pane`／herdr pane read），比對最後 6 列的結構。不得再只用管道輸出驗收。
3. backlog 的 SA-210 改成 Pending、排在最前面，備註寫「2026-12-16 使用者：補固定底部 bar（docs/evidence/SA-210-cc-fixed-bar-20261216.png）」。
4. 兩個角色的 Reply 都附 commit hash 與 `git log -1 --format=%h`。

**Artifact Location:**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
- /home/ubuntu/Workspace/oh-my-moda/docs/evidence/SA-210-cc-fixed-bar-20261216.png

**Steps:**
1. （sa）Read /home/ubuntu/Workspace/oh-my-moda/docs/evidence/SA-210-cc-fixed-bar-20261216.png（看圖），Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md 全檔。
2. （sa）截圖看不到的細節：WebFetch Claude Code 官方文件（上列網址）或在 scratch 目錄實機開 `claude` 觀察；把查到的事實與來源網址記下來。
3. （sa）Edit REQ-207：在 FR-207-11 之後加新 FR（例：FR-207-14 固定底部區），AC 區加對應 AC 與 pty 驗收方法（AC 第 2 點）；「Claude Code 行為（來源）」段加上截圖路徑與查到的來源。old_string 從步驟 1 的 Read 輸出逐字複製。
4. （sa）Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-210: REQ-207 補固定底部區（使用者 2026-12-16 截圖）" -- oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md docs/evidence/SA-210-cc-fixed-bar-20261216.png`，貼真實輸出；在本單 Reply 寫完成；再 `herdr agent prompt wD:pW "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-fixed-bar-sa-pm.md 步驟 5～6"`。
5. （pm）Read 本單 sa 的 Reply 與更新後的 REQ-207；用 Edit 改 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 的 SA-210 這一列：狀態 Redo → Pending，備註加上 AC 第 3 點的文字；排序放在 Pending 的最前面。
6. （pm）Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-210: Redo 重排 Pending 最前（使用者 2026-12-16）" -- oh-my-moda/docs/requirements/backlog.md`，貼真實輸出；在本單 Reply 寫排序與理由；`herdr agent prompt wD:pT` 通知 lead 派 moda swe（附本單路徑）。

**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）。使用者已指示不再回問：本單的任何不確定都由 sa（需求）／pm（排序）／lead（技術）自行決定，寫在 Reply，不列「待使用者裁決」。完工不通知 coordinator。

## Reply

**步驟 5–6 完成（pm）：**
- backlog SA-210：狀態 Redo → Pending（High），已加入備註「2026-12-16 使用者：補固定底部 bar（docs/evidence/SA-210-cc-fixed-bar-20261216.png）」，排在 Pending 最前（第 7 行，位於所有 Pending 行第 15 行之前）。
- 排序理由：使用者 2026-12-16 明確指示「要的。這個都不要再反問我問題。資料不足看直接拿我給的，或是網路上查資訊 自行補充到可以開工」，SA-210 為使用者直接要求的固定底部 bar 需求，REQ-207 已由 sa 補充固定底部區 FR/AC，故由 Redo 重排為 Pending 最高優先，交 lead 派 moda swe 實作。不改程式碼，不改其他 REQ 既有條目。
- Commit：3f2112c5ef54877761b1cbfb8051802085038463（`git log -1 --format=%h` = 3f2112c5）
- 已以 herdr agent prompt wD:pT 通知 lead 派 moda swe，附本單路徑 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-fixed-bar-sa-pm.md。

**步驟 1–4 完成（sa）：**
- 讀取截圖 docs/evidence/SA-210-cc-fixed-bar-20261216.png 與 REQ-207 全檔；查官方文件 https://code.claude.com/docs/en/statusline 與 https://code.claude.com/docs/en/interactive-mode 補充底部區、多行輸入、重繪事實。
- Edit REQ-207：補充「Claude Code 行為（來源）」段（截圖路徑與官方文件網址）、新增 FR-207-14（固定底部區：進度列／上分隔線／輸入列 `❯ `／下分隔線／狀態列／模式列；底部區固定、對話上方捲動；SIGWINCH 重繪；多行輸入往上長高；不印獨立 assistant 行；狀態列預設照 Claude Code 並與 REQ-076 互補）、新增 AC-207-14（固定底部區結構）、AC-207-15（pty 實測驗收，不再只用管道輸出）、開放問題與變更紀錄補充。
- Commit：b4a19ecd `SA-210: REQ-207 補固定底部區（使用者 2026-12-16 截圖）`（`git log -1 --format=%h` = b4a19ecd），分支 sa-210-fixed-bar，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-fixed-bar-sa，基於 main b446b9c5；未碰 main tree。

**Done：** SA-210-fixed-bar 步驟 1–6 皆完成。sa 步驟 1–4：Read 截圖與 REQ-207 全檔，查官方文件，Edit REQ-207 補充固定底部區 FR-207-14 / AC-207-14 / AC-207-15，commit b4a19ecd（分支 sa-210-fixed-bar，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-fixed-bar-sa，未碰 main tree）。pm 步驟 5–6：backlog SA-210 狀態 Redo → Pending（High）並排在 Pending 最前，備註「2026-12-16 使用者：補固定底部 bar（docs/evidence/SA-210-cc-fixed-bar-20261216.png）」，commit 3f2112c5（git log -1 --format=%h = 3f2112c5），已以 herdr agent prompt wD:pT 通知 lead 派 moda swe。不改程式碼，不改其他 REQ 既有條目。
