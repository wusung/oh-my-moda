**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** d065412a65d09f3ac4e6c33b1a08e0dc4c886ec8
**標題：** SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具與存取隔離（REQ-189）
**開立：** task_pr.py 2026-12-15 02:42:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task
- **Task ID：** SA-213（REQ-189 Worktree tools）
- **分支：** SA-213-swe-20261307
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261348.md（本輪：修 CI FAIL）、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261307.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md

## 本輪修正：CI lint job FAIL（run 49256248116、49357691071）
- **根因：** CI 在 PR 合併樹（main＋本分支）跑 `module_lint`。main 的 REQ-238 在 `Agent::run` 加入 8 行（main 基準 191）；本分支先前把基準下修到 126。合併樹 run＝134 > 126 → `VIOLATION fn agent.rs::run 134 > 基準 126` → `MODULE-LINT FAIL 1`。本機重現：`git merge --no-commit origin/main` 後 `module_lint.py --base origin/main`。
- **修正：** 合入 origin/main（1c2bc28f），以 `--write-baseline` 重寫基準：`agent.rs::run` 134、`cli/main.rs` 251、`main.rs::main` 141。相對 main 基準全為下修（無任何項目調高）。
- build-test、scripts-e2e、fmt 在兩個 run 均 success，只有 lint FAIL。

## Commits（git log --oneline main..HEAD，不含 main 端）
```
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

## 改動檔案與原因
| 檔案 | 原因 |
|---|---|
| crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs（新） | EnterWorktree：name?/path?（path 優先）、`git worktree add -b worktree-<name> <baseRef>`、切換既有 worktree、.worktreeinclude 複製 |
| crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs（新） | ExitWorktree：回原目錄並移除 worktree |
| crates/oh-my-moda-agent/src/tool/worktree_access.rs（新）＋ worktree_access/tests.rs | worktree 內部存取限制、隔離強制、blockWritesOutsideWorkingDirectories；狀態檔以 git 庫根定位 |
| crates/oh-my-moda-agent/src/tool/mod.rs、tool_render.rs | 工具註冊與 TUI 呈現 |
| crates/oh-my-moda-agent/src/agent.rs、loop_.rs、loop_/merge_args.rs（新） | worktree cwd 切換與 Bash 隔離；merge_args 拆出讓 process_tool_call 回到 lint 基準內 |
| crates/oh-my-moda-config/src/settings.rs、settings/context.rs（新）、settings/worktree.rs（新） | worktree.baseRef 與 blockWritesOutsideWorkingDirectories 設定欄位 |
| crates/oh-my-moda-config/src/permission_rules.rs | KNOWN_TOOLS 新增 tokens |
| scripts/module-baseline.json | 拆檔與合入 main 後下修基準 |
| docs/notes/swe/SA-213.md | swe 筆記 |

## 驗收條件（交接單 AC）
- 新增 enter_worktree_tool.rs／exit_worktree_tool.rs，schema 依 FR-189-01
- FR-189-02～15 各項（建立、切換、存取限制、Exit 回原目錄並移除、baseRef、.worktreeinclude、隔離強制、blockWritesOutsideWorkingDirectories、TUI、-p、權限／KNOWN_TOOLS、subagent 冒泡、PreToolUse matcher）
- KNOWN_TOOLS 新增 `enterworktree`、`exitreeworktree`（照交接單 AC 字面；疑為 `exitworktree` 筆誤，請 lead 裁決是否另修）

## 本機驗證（2026-12-15，HEAD d065412a＝含 main 的合併樹）
- `cargo check --workspace --tests`：Finished，無 error
- `cargo test --workspace --no-fail-fast`：rc=0，56 個 test result 全 ok
- `module_lint.py --base $(git merge-base origin/main HEAD)`：MODULE-LINT OK 131
- `bash_lint.py origin/main HEAD`：BASH-LINT OK 8；`doc-refs-test.sh`：E2E PASS 328；shellcheck error 0
- `cargo clippy`：本機 cargo-gate 擋（CARGO-GATE BLOCK clippy），以 CI 判定

🤖 Generated with [Claude Code](https://claude.com/claude-code)
