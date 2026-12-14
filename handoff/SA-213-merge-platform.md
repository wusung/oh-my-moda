**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 9a5629ac9232b9983a0dd6119c5b2c921f307184
**標題：** SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具與存取隔離（REQ-189）
**開立：** task_pr.py 2026-12-15 02:32:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task
- **Task ID：** SA-213（REQ-189 Worktree tools）
- **分支：** SA-213-swe-20261307
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261307.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md

## Commits（git log --oneline main..HEAD）
```
9a5629ac SA-213: 移除 worktree_access 測試中未使用的 test_settings（REQ-189）
914a71d6 SA-213: 修正 module lint 超標：worktree 設定與測試拆檔、process_tool_call 回到基準內（REQ-189）
325b2656 SA-213: 以 git 库根定位 worktree 狀態檔，修正進入/退出後找不到 state 的缺陷（REQ-189）
36ca7249 Merge branch 'main' into SA-213-swe-20261307
13ea366d SA-213: 修正 PR #113 review FAIL：baseRef 解析、worktree cwd 切換、Bash 工作樹隔離（REQ-189）
6ab5ab58 SA-213: 實作 worktree 存取隔離、.worktreeinclude 與 blockWritesOutsideWorkingDirectories（REQ-189）
31d953fd SA-213: 實作 worktree.baseRef 設定讀取與 blockWritesOutsideWorkingDirectories 欄位（REQ-189）
d7708962 SA-213: 修正 EnterWorktree／ExitWorktree 防護與 TUI 呈現（REQ-189）
dcd7011a SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）
```

## 改動檔案與原因
| 檔案 | 原因 |
|---|---|
| crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs（新） | EnterWorktree：name?/path?（path 優先）、`git worktree add -b worktree-<name> <baseRef>`、切換既有 worktree、.worktreeinclude 複製 |
| crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs（新） | ExitWorktree：回原目錄並移除 worktree |
| crates/oh-my-moda-agent/src/tool/worktree_access.rs（新）＋ worktree_access/tests.rs | worktree 內部存取限制、隔離強制、blockWritesOutsideWorkingDirectories；狀態檔以 git 庫根定位 |
| crates/oh-my-moda-agent/src/tool/mod.rs、tool_render.rs | 工具註冊與 TUI 呈現 |
| crates/oh-my-moda-agent/src/agent.rs、loop_.rs、loop_/merge_args.rs（新） | worktree cwd 切換與 Bash 隔離；merge_args 拆出讓 process_tool_call 回到 lint 基準內 |
| crates/oh-my-moda-config/src/settings.rs、settings/context.rs（新）、settings/worktree.rs（新） | worktree.baseRef 與 blockWritesOutsideWorkingDirectories 設定欄位（拆檔符合 module lint） |
| crates/oh-my-moda-config/src/permission_rules.rs | KNOWN_TOOLS 新增 enterworktree／exitworktree |
| scripts/module-baseline.json | 拆檔後下修基準 |
| docs/notes/swe/SA-213.md | swe 筆記（前次 review FAIL 原因） |

## 驗收條件（交接單 AC）
- 新增 enter_worktree_tool.rs／exit_worktree_tool.rs，schema 依 FR-189-01
- worktree 建立、切換、內部存取限制（FR-189-04）、Exit 回原目錄並移除（FR-189-05）、baseRef（FR-189-07）、.worktreeinclude（FR-189-08）、隔離強制（FR-189-09）、blockWritesOutsideWorkingDirectories（FR-189-10）、TUI（FR-189-11）、-p（FR-189-12）、權限／KNOWN_TOOLS（FR-189-13）、subagent 冒泡（FR-189-14）、PreToolUse matcher（FR-189-15）
- KNOWN_TOOLS 新增 enterworktree、exitworktree tokens

## 本機驗證（2026-12-15，HEAD 9a5629ac）
- `cargo check --workspace`：Finished，無 error
- `cargo test --workspace --no-fail-fast`：54 個 test binary ok；`d018_input_echo` 在全 workspace 並行時 3/4 FAIL（PTY 輸出空白／逾時），單獨序列重跑 `cargo test -p oh-my-moda-cli --test d018_input_echo -- --test-threads=1` 4/4 ok。本分支未改 oh-my-moda-cli／oh-my-moda-ui，判定為並行負載下 PTY 計時不穩，以 CI 為準
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 127

🤖 Generated with [Claude Code](https://claude.com/claude-code)
