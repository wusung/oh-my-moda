**Task ID:** D-032
**PR:** #427 https://github.com/wusung/oh-my-moda/pull/427
**分支：** D-032-swe-20261888
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-032-swe-20261888
**Head：** 735386c8a6f0d109853f05c13d2801535c3e4bb9
**標題：** worktree 隔離只套 linked worktree 與寫入
**開立：** task_pr.py 2026-12-20 03:41:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-032：worktree 隔離只套 linked worktree 與寫入

交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-032-swe-20261888.md

### 改動
- `worktree_access.rs` `detect_cwd_worktree_root()`：`git rev-parse --git-dir` 與 `--git-common-dir` 正規化後不同（linked worktree）才回傳根；一般 repo 主 working tree、submodule、非 git 目錄回 None。state 檔路徑（`state_dir`）不變。
- `is_path_allowed()`：`is_write=false` 直接允許（讀取回到一般權限流程，對標 Claude Code）；寫入 worktree 外仍拒絕（D-028 1a/1b/1c 行為不變）。
- `--permission-prompts auto` 說明（`args.rs`、`args/help.rs`、`setup.rs`）改為：無沙箱；路徑隔離只在 cwd 為 linked worktree 或 EnterWorktree 狀態下阻擋寫入 worktree 外；讀取不隔離。
- `worktree_access/tests.rs` 新增 4 個測試：一般 repo fallback=None、linked worktree 回傳根、跨 worktree 寫入（Write／Bash）被拒且本 worktree 寫入允許、讀取 repo 外（Read／Bash cat）不被拒。

### 驗證
- `cargo check --workspace --tests`：通過（只有既有 warning）
- `cargo test -p oh-my-moda-agent --lib worktree_access`：10 passed; 0 failed
- `cargo test --workspace --no-fail-fast`：1291 passed、2 failed（`sa201_paste_collapse` 兩項 PTY 逾時，輸出為空）；單獨重跑該檔 4 passed; 0 failed，與本改動無關

🤖 Generated with [Claude Code](https://claude.com/claude-code)
