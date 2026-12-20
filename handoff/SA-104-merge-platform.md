**Task ID:** SA-104
**PR:** #481 https://github.com/wusung/oh-my-moda/pull/481
**分支：** SA-104-swe-20261947
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261947
**Head：** 39683652eec5b8afc10f199d80296a52d8a75ba8
**標題：** Redo 背景會話改為真實程序（logs/attach/stop/rm/respawn）
**開立：** task_pr.py 2026-12-20 10:52:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-104（Redo：PM 更正判定 ACCEPTANCE FAIL，實作缺陷）
**分支:** SA-104-swe-20261947
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261947
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261947.md

```
39683652e SA-104: Redo 背景會話改為真實程序（--bg supervisor＋worker、logs 真實輸出、attach 恢復互動、stop/kill 終止程序、rm、respawn 重啟）
```

## 退回原因逐條對應

| 退回原因（docs/acceptance/SA-104.md PM 判定 08:55） | 修正 |
|---|---|
| 沒有真正的背景程序 | `--bg`/`--background`（新增 `--bg` 別名）由 `commands/background/daemon.rs` 處理：daemonize 前建立紀錄並在 stderr 印 short id；daemon 孫程序當 supervisor，以 `OMMD_BG_WORKER` 重新執行 ommd 當 worker。紀錄存 pid、pgid、log_path、conversation_id、argv、exit_code；worker 結束後寫入 `exited`＋exit_code。stdout 仍轉發給呼叫端（保留 AC-036-01）。 |
| `logs.rs` 只印標題 | 印出會話日誌檔（worker stdout＋stderr）最近 200 行；無輸出時 stderr 明確提示。 |
| `attach.rs` 只改 status | 先重播日誌，程序仍在跑時持續跟隨輸出到結束，再以 `ommd --resume <conversation>` 在前景恢復互動（cwd＝會話 cwd）；無對話可續接時明確錯誤。 |
| respawn 只改 status | 終止舊程序群組，以紀錄的 argv（前置 `--resume <conversation>`）在背景重新啟動，沿用同一紀錄；回報新 pid。無 id＝最新會話，`--all`＝全部。 |
| stop／rm（Redo 範圍） | `stop`/`kill`：SIGTERM 給程序群組（3 秒後 SIGKILL），狀態 `stopped`。`rm`：程序仍在跑時拒絕（`stop it first`），stopped／exited 可刪，連同日誌檔。`agents` 顯示即時狀態（程序消失顯示 `exited`）與 PID。 |
| 補測試 | `tests/sa104_background_flow.rs` 改用真實程序：echo mock 驗 `--bg` 輸出、`agents` exited、`logs` 真實內容、`attach` 重播並 `Session <conv> resumed`；不回應的 mock 端點維持執行中，驗 pid 存活、rm 拒絕、stop 終止 pid、respawn 產生新 pid、kill 終止、rm 刪紀錄與日誌；`respawn` 無 id 重啟最新。單元測試補 live_status／recent_lines。 |

## 驗收條件（qa 黑箱重驗 #1～#6）
- AC-104-01：`ommd --bg -p hi` 後 `ommd agents` 列出 ID／名稱／狀態（running／exited／stopped）與 PID。
- AC-104-02：`ommd attach <id>` 重播輸出並續接對話（stdin 空時印 `Session <uuid> resumed`；終端下進入互動）。
- AC-104-03：`ommd logs <id>` 印出會話真實輸出。
- AC-104-04：`ommd stop|kill <id>` 印 `Stopped session <id>`，程序已終止。
- AC-104-05：`ommd rm <id>` 印 `Removed session <id>`；執行中拒絕。
- AC-104-06：`ommd respawn [id]` 印 `Respawned session <id> (pid N)`，程序重新執行。

## 驗證
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` EXIT 0（107 個 test target，1507 passed／0 failed）。
- `module_lint.py`：MODULE-LINT OK；main.rs 降到 200 行內，基準檔移除 main.rs 兩項（只下修）。

## 未做與限制
- 退回檔沒有標「屬其他任務」的條件。
- 不帶 prompt 的 `--bg`（背景互動會話）：worker stdin 是 /dev/null，會依既有規則以 rc=2 結束，並記為 `exited`；ommd 目前沒有無 pty 的常駐互動模式，不在本單範圍。
- 僅支援 unix（沿用既有 daemonize 限制）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
