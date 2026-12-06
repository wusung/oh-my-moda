**Task ID:** SA-203
**From:** lead → **To:** swe-1082 (pane wD:pDV)
**Background:** 根據 backlog 項目 SA-203 (Plan mode 完整語意)，需實作 FR-203-01 至 FR-203-10 及相關 NFR，以使 ommd 的 plan mode 與 Claude Code 行為對齊。
**Assignee:** swe-1082 (pane wD:pDV)
**Scope:** 實作 REQ-203 檔案內容（docs/requirements/sa/REQ-203-plan-mode.md）逐項功能需求與非功能需求。
**Acceptance Criteria:** 參考 REQ-203 §驗收條件 (AC-203-01 至 AC-203-09)。
**Artifact Location:** 
- 工作樹路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1082
- 分支名稱: SA-203-swe-1082
**Steps:**
1. 從 develop 建立工作樹和分支：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-203-swe-1082 /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1082 develop
   ```
2. 進入工作樹：
   ```bash
   cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1082/oh-my-moda
   ```
3. 實作 plan mode 功能（修改 loop_.rs 和 slash_commands.rs）。
4. 提交變更：
   ```bash
   git add -u && git commit -m "SA-203: 實作 plan mode 完整語意"
   ```
5. 驗證可以乾淨合入 develop：
   ```bash
   git fetch origin develop
   git log --oneline develop..HEAD  # 應該顯示我們的修復提交
   git merge-base --is-ancestor develop HEAD && echo "develop is ancestor of HEAD" || echo "Need to rebase"
   # 如需要，先 rebase develop
   git rebase develop
   ```
6. 合入 develop：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only SA-203-swe-1082
   ```
7. 清理工作樹：
   ```bash
   cd /home/ubuntu/Workspace/oh-my-moda
   git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-1082
   ```
**Git log (develop..HEAD):**
53182fd SA-203: 修復 plan mode 無進度偵測邏輯
**cargo check --workspace 最後 5 行:**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
**Changed files:**
- crates/oh-my-moda-agent/src/loop_.rs: 修復 plan mode 無進度偵測邏輯，恢復重複工具呼叫檢查機制
- crates/oh-my-moda-agent/src/agent.rs: 修復編譯錯誤，將 vec![msgs, user_msgs].concat() 替換為正確的向量擴展
**Notes:** 不要載入任何 skill；依照 AGENTS.md §4.1 執行；完成後等待 platform 批次驗證。