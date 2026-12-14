**Task ID:** PARITY
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。基於 PARITY 對標 Claude Code 的分析，識出 ommd 與 Claude Code 的差距，需進行對齊實作。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 依照 PARITY-claude-code.md 分析，實作 ommd 與 Claude Code 2.1.337 的對齊，優先處理 P0 必需項目（預設互動、內建工具迴圈、CLAUDE.md 自動載入、hooks、session 基本續接）。
**Acceptance Criteria:** 參考 PARITY-claude-code.md 表格中的狀態欄位，將 ❌ 改為 ✅ 或 🟡（視具體項目而定），特別是：
1. 預設互動行為：bare ommd 應進入互動 REPL（TTY 時）
2. 內建工具迴圈：ommd 應可使用 Read/Edit/Write/Bash 等內建工具
3. CLAUDE.md 自動載入：啟動時自動載入專案根目錄 CLAUDE.md 並納入系統提示
4. hooks：實作 PreToolUse/Stop 等 hooks 系統
5. session 基本續接：--session-id 載入時應注入模型上下文
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md
2. Edit 檔案：依 PARITY 分析實作功能（主要涉及相關程式碼以對齊 Claude Code）
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `PARITY:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。