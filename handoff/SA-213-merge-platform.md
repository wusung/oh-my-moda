**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 36ca7249f2fffcba2f4e8be94d69cd3ce218623a
**標題：** 修正 PR 檢查失敗，實作 EnterWorktree／ExitWorktree 完整防護（REQ-189）
**開立：** task_pr.py 2026-12-14 15:05:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-213
**分支:** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261328.md
**Head:** 13ea366d (merge main 36ca7249)

## 本次修正與原因

PR #113 於 head 6ab5ab58 重驗仍 review agent FAIL。退回檔 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md 第二段列 3 項實作缺陷，本輪全部修正：

1. `resolve_base_ref()` 將 `worktree.baseRef` ("fresh"/"head") 原樣當作 git 修訂本（FR-189-07 / AC-189-06）
   - `enter_worktree_tool.rs`：fresh 解析為目前分支（`git branch --show-current`，失敗則 `main`）；head 解析為 HEAD（`git rev-parse HEAD`）；其他字串原樣傳遞；不再字串直通。

2. EnterWorktreeTool／ExitWorktreeTool 無 `set_current_dir`（FR-189-03 / AC-189-02）
   - `enter_worktree_tool.rs`：進入/切換 worktree 後以 `std::env::set_current_dir` 將處理序工作目錄切至目標 worktree。
   - `exit_worktree_tool.rs`：移除 worktree 前先還原原始目錄。

3. `worktree_access::tool_main_path`/`is_write_tool` 未納入 bash（FR-189-04/09 / AC-189-08）
   - `worktree_access.rs`：Bash 納入 `tool_main_path`（提取命令中的絕對/tilde 路徑）與 `is_write_tool`（啟發式偵測寫入命令），使 `blockWritesOutsideWorkingDirectories=true` 對 Bash 寫入生效；補 Bash 隔離單元測試。

附帶修正：`settings.rs` `from_file` 漏解析 `worktree` 區段，導致 `worktree.baseRef` 設定從檔案從未讀取並引致編譯錯誤（missing field `worktree`），現已補上。

## 修正提交（`git log --oneline main·..·HEAD`）

36ca7249 Merge branch 'main' into SA-213-swe-20261307
13ea366d SA-213: 修正 PR #113 review FAIL：baseRef 解析、worktree cwd 切換、Bash 工作樹隔離（REQ-189）
6ab5ab58 SA-213: 實作 worktree 存取隔離、.worktreeinclude 與 blockWritesOutsideWorkingDirectories（REQ-189）
31d953fd SA-213: 實作 worktree.baseRef 設定讀取與 blockWritesOutsideWorkingDirectories 欄位（REQ-189）
d7708962 SA-213: 修正 EnterWorktree／ExitWorktree 防護與 TUI 呈現（REQ-189）
dcd7011a SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）

## 驗收條件（REQ-189 AC-189-01~11）

- AC-189-01：EnterWorktreeTool({name}) 建立 worktree 並顯示 TUI 結果（⎿ 縮排＋…+N lines）
- AC-189-02：ExitWorktreeTool 回原目錄並移除 worktree（TUI 呈現）
- AC-189-03：worktree 內存取主工作樹外檔案被拒絕（worktree 隔離強制）
- AC-189-04：path 指向 .claude/worktrees 外部需顯式允許，非互動拒絕
- AC-189-05：worktree 內有未提交變更時 ExitWorktree 提示確認 [y/N]
- AC-189-06：worktree.baseRef 設定（預設 fresh，以目前分支為基礎）
- AC-189-07：.worktreeinclude 安全名單允許額外路徑存取
- AC-189-08：blockWritesOutsideWorkingDirectories=true 封鎖寫入工作樹外
- AC-189-09：-p 模式回傳 JSON 結果
- AC-189-10：KNOWN_TOOLS 註冊 enterworktree、exitreeworktree（已於 SA-213 原 commit 完成）
- AC-189-11：subagent 結果冒泡至主 session TUI（沿用既有機制）

本機已跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過（0 failed）；CI 仍為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
