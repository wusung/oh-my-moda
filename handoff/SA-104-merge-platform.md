**Task ID:** SA-104
**PR:** #284 https://github.com/wusung/oh-my-moda/pull/284
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** cc3224748f70981bb24dfd7891e5089548b93bdc
**標題：** SA-104: 背景會話管理頂層子命令 (REQ-104)
**開立：** task_pr.py 2026-12-17 21:21:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622/oh-my-moda
Dispatch: handoff/swe-20261622.md (本 worktree 無 docs/notes/swe/SA-104.md，依手冊略過)
Head: cc3224748f70981bb24dfd7891e5089548b93bdc
Title: SA-104: 背景會話管理頂層子命令 (REQ-104)

## 摘要
實作 REQ-104 背景會話管理子命令：`ommd agents` / `attach <id\|name>` / `logs <id\|name>` / `stop <id>` / `kill <id>` / `rm <id>` / `respawn [id]`（未指定 id 重新生成最後一個），作為 Claude Code `claude agents|attach|logs|stop|kill|rm|respawn` 的頂層子命令 parity。

## 改了哪些檔與原因
新增子命令檔（一個功能一個檔，各委派至既有 `commands::background::*` 單一實作來源，避免邏輯重複）：
- commands/agents.rs + agents/tests.rs （FR-104-01 / AC-104-01：列出 id/name/status）
- commands/attach.rs + attach/tests.rs （FR-104-02 / AC-104-02：附加，找不到回「Error: background session \"<id>\" not found」並 exit 1）
- commands/logs.rs + logs/tests.rs （FR-104-03 / AC-104-03：顯示日誌）
- commands/stop.rs + stop/tests.rs （FR-104-04 / AC-104-04：停止並回確認）
- commands/kill.rs + kill/tests.rs （FR-104-04：stop 別名）
- commands/rm.rs + rm/tests.rs （FR-104-05 / AC-104-05：僅在 stopped 時移除，否則回錯誤）
- commands/respawn.rs + respawn/tests.rs （FR-104-06 / AC-104-06：省略 id 重新生成最後一個）
- commands/background/tests.rs：BackgroundSessionStore 純邏輯（建立/列出/尋找/短 id/UUID/名稱/設定狀態/僅 stopped 可移除/最新優先），臨時目錄執行不碰真實存放處

登記：
- commands/mod.rs：mod agents/attach/kill/logs/respawn/rm/stop（依字母序，非檔尾）
- args.rs：Commands enum 新增 7 個頂層變體；壓縮欄位註解使 args.rs 維持 795 行（≤800 上限）
- app.rs：run_command 新增 7 個分派分支
- commands/background/mod.rs：新增 pub(crate) 重出口（agents_run/attach_run/kill_run/logs_run/rm_run/stop_run/respawn_run），供頂層子命令呼叫

## 驗收條件
- AC-104-01：`ommd agents` 列出所有背景會話（id/name/status/created/cwd）
- AC-104-02：`ommd attach <existing-session-id>` 附加並設定 running
- AC-104-03：`ommd logs <session-id>` 顯示該會話日誌摘要
- AC-104-04：`ommd stop <session-id>` 停止並回「Stopped session <id>」
- AC-104-05：`ommd rm <session-id>` 移除並回「Removed session <id>」
- AC-104-06：`ommd respawn` / `ommd respawn <session-id>` 重新生成（省略 id 取最新）
- NFR-104-02：不存在的 id/name 回明確錯誤並非零結束
- NFR-104-03：會話以 `~/.moda/background-sessions`（或 OMMD_BACKGROUND_SESSIONS_DIR）隔離

## 驗證結果
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：EXIT 0，全過（bin 141 通過，含新增 14 測試）
- python3 -I scripts/py/module_lint.py --repo <worktree>：LINT_EXIT=0，無新違規（args.rs 795 ≤ 800）

純文件：否。大量刪除：否。
