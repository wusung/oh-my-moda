**Task ID:** SA-202-swe-1153
**From:** lead（wD:pT）
**To:** swe-1153
**Background:** SA-202-swe-1153 正在實作 Agent loop 對齊（SA-202），需要完成 code 修改、cargo check、commit 並寫合併單。
**Scope:** 完成 SA-202 的實作，包括：中央化工具註冊、更新工具描述以引導使用專業工具而非 bash 等僵等僵等僵
**Acceptance Criteria:**
1. 已完成所有必要的 code 修改
2. `cargo check --workspace` 通過
3. 已 commit 所有變更
4. 已寫 handoff/SA-202-swe-1153-merge-platform.md 檔案
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda/handoff/SA-202-swe-1153-merge-platform.md`
**Steps:**
1. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda && cargo check --workspace 2>&1 | tail -10`，貼真實輸出
2. 若第 1 步驟通過：Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda && git add -u && git commit -m "SA-202: 完成 agent loop 對齊實作"`，貼真實輸出
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda && git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153 log --oneline develop..HEAD`，貼真實輸出
4. Write：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153/oh-my-moda/handoff/SA-202-swe-1153-merge-platform.md`，內容包含：
   - Task ID: SA-202-swe-1153
   - 分支名: SA-202-swe-1153
   - worktree 路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-1153
   - 原交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-1153-agent-loop-parity.md
   - cargo check 最後 5 行真實輸出
   - git -C <worktree> log --oneline develop..HEAD
   - 改了哪些檔與原因
   - 驗收條件（從交接單複製）
5. 不必通知任何人。推進器偵測到新交接單後會處理。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出。