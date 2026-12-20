**Task ID:** SA-104
**PR:** #481 https://github.com/wusung/oh-my-moda/pull/481
**分支：** SA-104-swe-20261947
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261947
**Head：** d4c96e4efc961082d1b787bc291e339b9c122178
**標題：** Redo 背景會話改為真實程序（logs/attach/stop/rm/respawn）
**開立：** task_pr.py 2026-12-20 12:49:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-104（Redo：PM 更正判定 ACCEPTANCE FAIL，實作缺陷；本輪修 PR #481 與 main 衝突）
**分支:** SA-104-swe-20261947
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261947
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261955.md（前一輪：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261947.md）

```
b20aaa4b0 SA-104: merge main 解 module-baseline.json 衝突（interactive_loop 取 main 241，main.rs 兩項維持刪除）
39683652e SA-104: Redo 背景會話改為真實程序（--bg supervisor＋worker、logs 真實輸出、attach 恢復互動、stop/kill 終止程序、rm、respawn 重啟）
```

## 本次修正（2026-12-20 swe-20261955）
- 退回原因：PR #481 與 main 衝突（head 39683652e）。
- `git merge main`（未 rebase）：唯一衝突 `scripts/module-baseline.json`。main 端 `interactive_loop` 下修 247→241；本分支已把 main.rs 降到 192 行並刪除 main.rs 兩項基準。解法：`interactive_loop` 取 241，main.rs 兩項維持刪除（只下修）。
- `module_lint.py`：MODULE-LINT OK 394。
- 筆記：docs/notes/swe/SA-104.md 新增 `## 2026-12-20 swe-20261955`。

## 退回原因逐條對應（前一輪 Redo）

| 退回原因（docs/acceptance/SA-104.md PM 判定 08:55） | 修正 |
|---|---|
| 沒有真正的背景程序 | `--bg`/`--background` 由 `commands/background/daemon.rs` 處理：daemon 孫程序當 supervisor，以 `OMMD_BG_WORKER` 重新執行 ommd 當 worker；紀錄存 pid、pgid、log_path、conversation_id、argv、exit_code。 |
| `logs.rs` 只印標題 | 印出會話日誌檔（worker stdout＋stderr）最近 200 行。 |
| `attach.rs` 只改 status | 重播日誌、跟隨輸出至結束，再以 `ommd --resume <conversation>` 前景恢復互動。 |
| respawn 只改 status | 終止舊程序群組，以紀錄的 argv（前置 `--resume`）背景重啟，回報新 pid。 |
| stop／rm | `stop`/`kill` SIGTERM 程序群組（3 秒後 SIGKILL）；`rm` 執行中拒絕，否則連同日誌刪除。 |
| 補測試 | `tests/sa104_background_flow.rs` 改驗真實程序（pid 存活／終止、日誌內容、resume 輸出）。 |

## 驗收條件（qa 黑箱重驗 #1～#6）
- AC-104-01：`ommd --bg -p hi` 後 `ommd agents` 列出 ID／名稱／狀態（running／exited／stopped）與 PID。
- AC-104-02：`ommd attach <id>` 重播輸出並續接對話（stdin 空時印 `Session <uuid> resumed`；終端下進入互動）。
- AC-104-03：`ommd logs <id>` 印出會話真實輸出。
- AC-104-04：`ommd stop|kill <id>` 印 `Stopped session <id>`，程序已終止。
- AC-104-05：`ommd rm <id>` 印 `Removed session <id>`；執行中拒絕。
- AC-104-06：`ommd respawn [id]` 印 `Respawned session <id> (pid N)`，程序重新執行。

## 驗證（merge main 後）
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：EXIT 0（108 個 test target，1515 passed／0 failed）。

## 未做與限制
- 退回檔沒有標「屬其他任務」的條件。
- 不帶 prompt 的 `--bg`（背景互動會話）：worker stdin 為 /dev/null，依既有規則 rc=2 結束並記為 `exited`；不在本單範圍。
- 僅支援 unix（沿用既有 daemonize 限制）。
- 推進器另一則訊息指向舊分支 SA-104-swe-20261622（PR #340 已由 lead 作廢）；依本輪交接單沿用 SA-104-swe-20261947，未在舊分支開 PR。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #481 5e1709f0f0107248eae8780f411aa0660c9a64e7（pr_merge.py）
