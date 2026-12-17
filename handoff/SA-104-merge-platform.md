**Task ID:** SA-104
**PR:** #284 https://github.com/wusung/oh-my-moda/pull/284
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** 47d3db3f1575643c5a61c53a6bbf7808b4f330b0
**標題：** SA-104: 背景會話管理頂層子命令 (REQ-104)
**開立：** task_pr.py 2026-12-17 21:51:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
Dispatch: handoff/swe-20261630.md
Head: 47d3db3f (git log --oneline main..HEAD 見下方)
Title: SA-104: 背景會話管理頂層子命令 (REQ-104)

## 本次修正與原因
PR #284 CI FAIL（run 50062642233），退回檔 handoff/SA-104-verify-fail.md：「CI FAIL 50062642233 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）」；分類實作缺陷。

本地於分支 cc322474 與併入 main 後（git merge main，不 rebase；目前 HEAD 47d3db3f）重複驗證：
- cargo check --workspace--tests：通過
- cargo test --workspace --no-fail-fast：EXIT 0，全過
- cargo clippy --workspace：無錯誤
- python3 -I scripts/py/module_lint.py --base 98802ab9：LINT_EXIT=0（args.rs 795 ≤ 800）

CI 失敗無法在本地重複；既存測試 tests/sa201_paste_collapse.rs（SA-200 貼上測試，非 SA-104 程式碼）本地曾出現 10s 逾時失敗，其餘輪次皆過，疑似 CI 並行下偶發，屬其他任務不在本範圍內，未動。詳見 docs/notes/swe/SA-104.md（與修正同一個 commit）。

## git log --oneline main..HEAD
b08a03e5 Merge branch 'main' into SA-104-swe-20261622
cc322474 SA-104: 實作背景會話管理頂層子命令 (REQ-104)

## 驗收條件（與原 PR 一致，不變）
- AC-104-01：`ommd agents` 列出所有背景會話（id/name/status/created/cwd）
- AC-104-02：`ommd attach <existing-session-id>` 附加並設定 running
- AC-104-03：`ommd logs <session-id>` 顯示該會話日誌摘要
- AC-104-04：`ommd stop <session-id>` 停止並回「Stopped session <id>」
- AC-104-05：`ommd rm <session-id>` 移除並回「Removed session <id>」
- AC-104-06：`ommd respawn` / `ommd respawn <session-id>` 重新生成（省略 id 取最新）
- NFR-104-02：不存在的 id/name 回明確錯誤並非零結束
- NFR-104-03：會話以 `~/.moda/background-sessions`（或 OMMD_BACKGROUND_SESSIONS_DIR）隔離

## 改了哪些檔與原因
- docs/notes/swe/SA-104.md：新增 2026-12-17 swe-20261630 筆記（結果／根因／教訓）。

純文件：否（PR 仍含 cc322474 SA-104 程式碼）。大量刪除：否。
