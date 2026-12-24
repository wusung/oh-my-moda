**Task ID:** SA-082
**PR:** #799 https://github.com/wusung/oh-my-moda/pull/799
**分支：** SA-082-swe-20262401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20262401
**Head：** 27e327617304cc5208ff100a06b3c094e6e05e64
**標題：** Redo SA-082: --resume 接受 rm 顯示的短 ID
**開立：** task_pr.py 2026-12-24 22:57:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-082
**分支：** SA-082-swe-20262401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20262401
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-swe-20262401.md
**Commits（main..HEAD）：**
```
27e327617 SA-082: Redo --resume 接受 rm 顯示的短 ID
```

## 範圍
驗收檔 `docs/acceptance/SA-082.md` 的 v0.8.0-rc.18 重驗（6dda6cdcc）FAIL 條目逐條判定：

| 條目 | 判定 | 處理 |
|---|---|---|
| #4b `--resume <rm 顯示的短ID>` 移除後恢復 | 屬本任務 | 本 PR 修正 |
| #1、#2、#3a、#3b、#4a | 功能於 v0.9.0 由 SA-104 修好（PR #481） | 不實作（屬其他任務） |
| #5a～#5c `respawn --all` | 由 D-127 處理（併入 D-114，歸線 v0.11.0） | 不實作（屬其他任務） |

## 修正（AC-062-04）
- `rm` 刪除背景會話紀錄前，若有 `conversation_id`，寫入 `<背景會話目錄>/removed/<短ID>.json`（`store.rs` `note_removed`）。
- 新增 `BackgroundSessionStore::conversation_for_short_id`：先以短 ID 前綴查現存紀錄，再查 `removed/` 對照；後者只接受 8 位十六進位短 ID（避免使用者輸入造成路徑跳脫）。
- `--resume <raw>`（`app.rs`）：會話名稱無命中時，改以 `conversation_for_short_id` 解析並走既有 load＋task 相容檢查；名稱命中優先，行為不變。

## 測試
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：全部 `test result` 行 0 failed，合計 passed=4094 failed=0（`commands::background::tests::conversation_resolves_by_short_id_after_rm` ok）。

## 未做（逐條）
- #1～#3b、#4a：SA-104（v0.9.0）已修，此 PR 不重做。
- #5a～#5c：D-127 範圍，此 PR 不動 `respawn`。

## 驗收條件
- AC-062-04：`rm <id>` 後 `--resume <同一短ID>` 可恢復對話（待 qa 於部署後實測）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
