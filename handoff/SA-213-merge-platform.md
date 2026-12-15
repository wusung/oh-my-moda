**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 352163b63ada32b58e0e2ee3c429cb70b5a97fa6
**標題：** SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具與存取隔離（REQ-189）
**開立：** task_pr.py 2026-12-15 07:35:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task
- **Task ID：** SA-213（REQ-189 Worktree tools）
- **分支：** SA-213-swe-20261307
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261376.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md

## 本輪修正：PR #113 與 main 衝突退回（推進器規則 10）
- 與 main 合併解決分支衝突（`git merge main`，不 rebase），HEAD 352163b6
- module-baseline.json 下修（相對 main 僅下修，未調高）：
  - `loop_.rs` 1374→1371、`loop_.rs::process_tool_call` 141→136、`agent.rs::run` 164 與 main 同值
- docs/notes/swe/SA-213.md 追加 `## 2026-12-15 swe-20261376` 筆記（結果、根因、教訓）

## 實作缺陷修正狀況（依 handoff/SA-213-verify-fail.md 各重驗段）
全部缺陷已在 HEAD d065412a 對應到程式碼：
- ExitWorktreeTool 移除前檢查未提交變更並詢問使用者 [y/N]（FR-189-05）
- resolve_base_ref() 讀取 settings.worktree.base_ref（fresh/head）（FR-189-07）
- EnterWorktreeTool path 指向 .claude/worktrees/ 外部時要求互動確認（FR-189-03/04）
- TUI 呈現：● EnterWorktreeTool(<name|path>)、● ExitWorktreeTool，⎿ 縮排結果＋… +N lines（tool_render.rs）（FR-189-11）
- worktree 存取隔離、.worktreeinclude、blockWritesOutsideWorkingDirectories，由 loop_.rs process_tool_call 強制；狀態檔以 git 庫根定位（FR-189-04/08/09/10）

## Commits（git log --oneline main..HEAD，不含 main 端）
```
352163b6 SA-213: 合併 main 並下修 module lint 基準（REQ-189）
d065412a SA-213: 合入 main 並修正 PR 合併樹 module lint FAIL（REQ-189）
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

## 驗收條件（交接單 AC）
- 新增 enter_worktree_tool.rs／exit_worktree_tool.rs，schema 依 FR-189-01
- FR-189-02～15 各項（建立、切換、存取限制、Exit 回原目錄並移除、baseRef、.worktreeinclude、隔離強制、blockWritesOutsideWorkingDirectories、TUI、-p、權限／KNOWN_TOOLS、subagent 冒泡、PreToolUse matcher）
- KNOWN_TOOLS 新增 enterworktree、exitreeworktree

## 本機驗證（2026-12-15，HEAD 352163b6＝含 main 的合併樹）
- `cargo check --workspace --tests`：Finished，無 error
- `cargo test --workspace --no-fail-fast`：rc=0，全部 ok
- `module_lint.py`：MODULE-LINT OK 151；`--base main`：MODULE-LINT OK 151（基準僅下修，未調高）

PR 保持開著，重推後同一張 PR 更新、重新 review。不合併、不移除 worktree。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #113 fed5e5c942b2d24a0c2e43ac2bfd8ee3d194fd10（pr_merge.py）
