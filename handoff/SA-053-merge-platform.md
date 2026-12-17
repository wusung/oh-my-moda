**Task ID:** SA-053
**PR:** #296 https://github.com/wusung/oh-my-moda/pull/296
**分支：** SA-053-swe-20261660
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-053-swe-20261660
**Head：** 4fc4c32b5101ad0ac5e3061c5eac1f674b2b30df
**標題：** Redo SA-053: --teleport fail-closed session restore
**開立：** task_pr.py 2026-12-18 03:23:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-053 --teleport fail-closed session restore（修正重推，PR #296 更新）

## Task ID
SA-053

## 分支
SA-053-swe-20261660

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-053-swe-20261660

## 本次修正與原因
PR #296 review agent FAIL（合入 main 前擋下）：`--teleport` 載入會話後未把傳送狀態寫入 `Agent`（`teleport_mode`、`teleport_current`、`teleport_origin` 全保留 `Agent::new` 預設值），導致啟動後裸 `/teleport` 回覆「尚未進入傳送模態」，無法返回啟動時載入的會話；以 `/teleport <other>` 切換後也找不回來源（`teleport_origin` 為 None）。違反 REQ-053 AC-053-01（進入傳送模式）與 AC-053-04（提供從傳送會話返回的方式）。

修正：CLI 啟動路徑在 `attach_history` 同時寫入 `Agent` 傳送狀態（teleport_mode=true，teleport_origin/teleport_current 皆為載入的會話），使 `/teleport` 能返回或切換會話。app.rs 的 fail-closed 解析與互動式 `/teleport` 邏輯本身不動。
只修本任務的問題；未做「屬其他任務／阻塞於其他 REQ」條件（本退回檔無此類條件）。

## Commits（main..HEAD）
4fc4c32b5 SA-053: --teleport 啟動時將傳送目標與來源寫入 Agent 狀態（teleport_mode／teleport_origin／teleport_current），使裸 /teleport 能返回啟動載入的會話（REQ-053 AC-053-01／AC-053-04）
40e4d64e7 SA-053: Redo --teleport fail-closed session restore (fix stub)

## 驗收條件（REQ-053）
- AC-053-01：`ommd --teleport` 恢復一個會話並進入傳送模式
- AC-053-02：`ommd --teleport <session_id>` 傳送到指定會話
- AC-053-03：傳送後能在目標會話執行命令並看到結果
- AC-053-04：提供從傳送會話返回的方式（裸 `/teleport`）

## 本機驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：全部通過（exit 0）
- `module_lint`：MODULE-LINT OK（interactive_loop / default::run 行數與基準相同，未新增違規）

不合併，不碰 main；推送後由推進器開 review tab 審查。

**已合入：** PR #296 0c7804cb2aa39a5c4deef07737a55968f4432038（pr_merge.py）
