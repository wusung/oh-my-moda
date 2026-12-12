**Task ID:** SA-202-swe-1153
**From:** lead（wD:pT）
**To:** swe-1153
**Background:** SA-202-swe-1153 需要完成 Agent loop 對齊實作，包括中央化工具註冊、更新工具描述等。
**Scope:** 完成 SA-202 的實作並提交合併單。
**Acceptance Criteria:**
1. `cargo check --workspace` 通過
2. 已 commit 所有變更
3. 已寫 handoff/SA-202-swe-1153-merge-platform.md
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda/handoff/SA-202-swe-1153-merge-platform.md`
**Steps:**
1. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda && cargo check --workspace 2>&1 | tail -10`，貼真實輸出
2. 若第 1 步驟通過：Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda && git add -u && git commit -m "SA-202: 完成 agent loop 對齊實作"`，貼真實輸出
3. Write：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda/handoff/SA-202-swe-1153-merge-platform.md`，內容包含：
   - Task ID: SA-202-swe-1153
   - 分支名: SA-202-swe-1153
   - worktree 路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153
   - 原交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-1153-agent-loop-parity.md
   - cargo check 最後 5 行真實輸出
   - git -C <worktree> log --oneline develop..HEAD
   - 改了哪些檔與原因（可參考最近的 commit）
   - 驗收條件（從交接單複製）
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出。