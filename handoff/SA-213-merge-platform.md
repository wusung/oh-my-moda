**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 6ab5ab58140e81724bb5cf0fea57904b131c547f
**標題：** 修正 PR 檢查失敗，實作 EnterWorktree／ExitWorktree 完整防護（REQ-189）
**開立：** task_pr.py 2026-12-14 10:08:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-213
**分支:** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261320.md
**Head:** 6ab5ab58 SA-213: 實作 worktree 存取隔離、.worktreeinclude 與 blockWritesOutsideWorkingDirectories（REQ-189）

## 本次修正與原因

PR #113（head dcd7011a）review agent FAIL，退回檔 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md 列 5 項實作缺陷。本輪在原分支修正全部 5 項：

1. **ExitWorktreeTool 移除 worktree 前未檢查未提交的變更，也未詢問使用者**（FR-189-05 / AC-189-05）
   - `exit_worktree_tool.rs`：移除前執行 `git status --porcelain` 檢查；有未提交變更時詢問「工作樹內有未提交的變更，是否仍要移除？[y/N]」，使用者輸入 y 才移除，n 則保持不變；非互動環境預設拒絕。

2. **`resolve_base_ref()` 永遠使用 `git branch --show-current`，未從設定讀取 fresh/head**（FR-189-07 / AC-189-06）
   - `settings.rs`：新增 `WorktreeSettings.base_ref`（預設 "fresh"）與 `Settings.worktree` 欄位。
   - `enter_worktree_tool.rs`：`resolve_base_ref()` 從 `Settings.worktree.base_ref` 讀取；`EnterWorktreeTool::new()` 接受 `Arc<Settings>`。
   - `agent.rs`：傳遞 `Settings` 給 `EnterWorktreeTool::new()`。

3. **EnterWorktreeTool `path` 指向 `.claude/worktrees/` 外部時，未實作額外權限批准**（FR-189-03/04 / AC-189-04）
   - `enter_worktree_tool.rs`：新增 `is_inside_worktrees_dir()` 與 `confirm_external_worktree()`；外部有效 worktree 需使用者顯式輸入 y 才允許進入，非互動環境拒絕。

4. **TUI 呈現未實作**（FR-189-11 / AC-189-01/02）
   - `tool_render.rs`：`display_name()` 新增 `EnterWorktreeTool`/`ExitWorktreeTool` 對應；`tool_summary()` 新增兩工具的參數摘要（name/path），結果以 `⎿` 縮排顯示。

5. **Worktree 內部存取隔離、`.worktreeinclude` 安全名單、`blockWritesOutsideWorkingDirectories`、風險 worktree 移除額外權限均未實作**（FR-189-04/06/08/09/10 / AC-189-03/07/08）
   - 新增 `tool/worktree_access.rs`：`current_worktree_root()` 讀取 enter state；`read_worktree_include()` 讀取 `.worktreeinclude`（忽略註解與空行）；`is_path_allowed()` 檢查路徑是否在 worktree 內或安全名單內；`block_writes_outside_working_directories` 為 true 時封鎖寫入工作樹外。
   - `loop_.rs`：`process_tool_call` 在工具執行前檢查 worktree 存取隔離，違規則拒絕並回錯誤。
   - `tool/mod.rs`：註冊 `worktree_access` 模組。

## 改動檔案

- `oh-my-moda/crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs`：baseRef 從 Settings 讀取；外部 worktree 權限確認；new() 接受 Settings
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs`：移除前檢查未提交變更並詢問確認
- `oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs`：EnterWorktreeTool／ExitWorktreeTool TUI 呈現
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：傳遞 Settings 給 EnterWorktreeTool
- `oh-my-moda/crates/oh-my-moda-config/src/settings.rs`：新增 WorktreeSettings.base_ref 與 PermissionsSettings.block_writes_outside_working_directories
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/worktree_access.rs`（新）：worktree 存取控制（隔離、.worktreeinclude、blockWritesOutsideWorkingDirectories）
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs`：註冊 worktree_access 模組
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`：process_tool_call 加入 worktree 存取檢查
- `docs/notes/swe/SA-213.md`（新）：本輪筆記

## 驗收條件（REQ-189 AC-189-01~11）

- AC-189-01：EnterWorktreeTool({name}) 建立 worktree 並顯示 TUI 結果（⎿ 縮排＋…+N lines）
- AC-189-02：ExitWorktreeTool 回原目錄並移除 worktree（TUI 呈現）
- AC-189-03：worktree 內存取主工作樹外檔案被拒絕（worktree 隔離強制）
- AC-189-04：path 指向 .claude/worktrees/ 外部需顯式允許，非互動拒絕
- AC-189-05：worktree 內有未提交變更時 ExitWorktree 提示確認 [y/N]
- AC-189-06：worktree.baseRef 設定（預設 fresh，以目前分支為基礎）
- AC-189-07：.worktreeinclude 安全名單允許額外路徑存取
- AC-189-08：blockWritesOutsideWorkingDirectories=true 封鎖寫入工作樹外
- AC-189-09：-p 模式回傳 JSON 結果
- AC-189-10：KNOWN_TOOLS 註冊 enterworktree、exitreeworktree（已於 SA-213 原 commit 完成）
- AC-189-11：subagent 結果冒泡至主 session TUI（沿用既有機制）

不在本機編譯（build／test 由 GitHub Actions 判定）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
