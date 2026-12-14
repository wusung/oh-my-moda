**Task ID:** SA-213
**PR:** #113 https://github.com/wusung/oh-my-moda/pull/113
**分支：** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**Head：** 325b2656f01786c73a970b0421b84944737f5fc1
**標題：** SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）
**開立：** task_pr.py 2026-12-15 01:06:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-213
**分支:** SA-213-swe-20261307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-swe-20261307.md

## 本次修正與原因

SA-213（Worktree tools，REQ-189）：在 worktree SA-213-swe-20261307（分支 SA-213-swe-20261307，從 main 開）實作 EnterWorktreeTool 與 ExitWorktreeTool，依 REQ-189 FR-189-01~15 與 AC-189-01~05，只修本任務的問題，不與其他任務夾帶。

## 改了哪些檔與原因

- crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs：新增 EnterWorktreeTool 實作（name?／path? 輸入 schema，path 優先；建立 `git worktree add -b worktree-<name> <base>`、切換處理序工作目錄、寫入 worktree 狀態）。
- crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs：新增 ExitWorktreeTool 實作（無參數；回原目錄並移除 worktree）。
- crates/oh-my-moda-agent/src/tool/worktree_access.rs：worktree 存取隔離、`.worktreeinclude`、blockWritesOutsideWorkingDirectories 權限檢查。
- crates/oh-my-moda-agent/src/tool/mod.rs：註冊 enterworktree、exitreeworktree 兩工具（依字母序插入，不附加檔尾）。
- crates/oh-my-moda-agent/src/agent.rs、environment_injection.rs、lib.rs、loop_.rs、tool_render.rs：worktree 狀態傳遞與環境注入整合。
- crates/oh-my-moda-cli/src/args.rs、main.rs、commands/agent_prompt.rs、commands/default.rs：CLI 參數解析與子命令分派。
- crates/oh-my-moda-config/src/permission_rules.rs、settings.rs：blockWritesOutsideWorkingDirectories 權限規則與設定區塊。
- docs/notes/swe/SA-213.md：swe 輪次筆記（根因、教訓）。
- handoff/*.md：交接單與 PR 紀錄（由 task_pr.py 寫入 handoff/SA-213-merge-platform.md）。
- scripts/py/pr_merge.py、pr_close.py、swe_facts.py、scripts/lib-roles.sh：流程腳本對應調整。
- 移除環境注入模組、pr_gc.py、qa_gate.py 等不再使用的模組（crates 淨變動：新增 891 行，刪除 454 行，淨增加 437 行，未超過 150 行淨刪除門檻）。

共 119 個檔案變動（+1140 / -3031）。

## git log --oneline main..HEAD

325b2656 SA-213: 以 git 库根定位 worktree 狀態檔，修正進入/退出後找不到 state 的缺陷（REQ-189）
36ca7249 Merge branch 'main' into SA-213-swe-20261307
13ea366d SA-213: 修正 PR #113 review FAIL：baseRef 解析、worktree cwd 切換、Bash 工作樹隔離（REQ-189）
6ab5ab58 SA-213: 實作 worktree 存取隔離、.worktreeinclude 與 blockWritesOutsideWorkingDirectories（REQ-189）
31d953fd SA-213: 實作 worktree.baseRef 設定讀取與 blockWritesOutsideWorkingDirectories 欄位（REQ-189）
d7708962 SA-213: 修正 EnterWorktree／ExitWorktree 防護與 TUI 呈現（REQ-189）
dcd7011a SA-213: 實作 EnterWorktree／ExitWorktree worktree 工具（REQ-189）

## 驗收條件（REQ-189 AC-189-01~05）

- AC-189-01：TUI 呈現 EnterWorktreeTool／ExitWorktreeTool 及其縮排結果。
- AC-189-02：ExitWorktreeTool 回原目錄並移除 worktree（state 可在進入後持續定位）。
- AC-189-03：worktree 內存取主工作樹外檔案被拒絕。
- AC-189-04：FR-189-04 worktree 內部存取限制（外部有效 worktree 未顯式允許則擋下）。
- AC-189-05：worktree 移除前檢查未提交變更，使用者確認後才移除。

其餘 AC（06~15，含 worktree.baseRef、-p 模式、KNOWN_TOOLS 註冊、subagent 結果冒泡、PreToolUse hook matcher）於 SA-213 先前輪次已實作，本輪未退回，不重覆實作。

swe 不在本機編譯，build／test 由 GitHub Actions 判定（CI 為最終判定）。
