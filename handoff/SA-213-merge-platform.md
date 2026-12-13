**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** dcd7011ae7116558749f212b15180d372f12b0d3
**標題：** SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）
**開立：** task_pr.py 2026-12-14 04:06:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）

**Task ID:** SA-213
**分支:** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261307.md
**Head:** dcd7011a SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）

## 改動摘要

新增 EnterWorktreeTool 與 ExitWorktreeTool 兩個內建工具，依 REQ-189 FR-189-01~15 實作：

- `oh-my-moda/crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs`（新）：EnterWorktreeTool，支援 `name`（建立新 worktree）與 `path`（切換既有 worktree，path 優先），輸入 schema 僅含 name?／path?，additionalProperties: false。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs`（新）：ExitWorktreeTool，無參數，回原目錄並移除 worktree。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs`：依字母序註冊 enter_worktree_tool、exit_worktree_tool 模組與 pub use。
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：在 get_ommd_default_tools 與 get_tools_by_names 註冊 EnterWorktreeTool／ExitWorktreeTool。
- `oh-my-moda/crates/oh-my-moda-config/src/permission_rules.rs`：KNOWN_TOOLS 新增 enterworktree、exitreeworktree tokens。

## 驗收條件（REQ-189 AC-189-01~11）

- EnterWorktreeTool({name: "feature-x"}) 建立 `.claude/worktrees/feature-x` 並切換分支 `worktree-feature-x`
- ExitWorktreeTool 回到原始目錄並移除 worktree
- worktree 內部存取限制（工作樹外檔案存取被拒絕）
- 非 git worktree 路徑作為 path 時回傳錯誤
- worktree 內有未提交變更時 ExitWorktree 提示確認
- worktree.baseRef 設定（預設 fresh，以目前分支為基礎）
- .worktreeinclude 安全名單
- worktree 隔離強制（預設阻擋存取工作樹外檔案）
- blockWritesOutsideWorkingDirectories 權限
- TUI 呈現：● EnterWorktreeTool(<name|path>) / ● ExitWorktreeTool，⎿ 縮排結果
- -p 模式回傳 JSON 結果
- KNOWN_TOOLS 註冊 enterworktree、exitreeworktree；deny 規則可整體停用
- subagent 結果冒泡至主 session TUI
- PreToolUse hook matcher 可匹配 EnterWorktreeTool／ExitWorktreeTool

不在本機編譯（build／test 由 GitHub Actions 判定）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
