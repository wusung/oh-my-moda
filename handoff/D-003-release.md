**Task ID:** D-003（缺陷：ommd --interactive EOF 無限輸出致 OOM；Source=defect，High）
**From:** lead / swe（swe-1034）
**To:** Platform
**Main Hash:** a642d72
**分支狀態:** 已 merge 進 main（fast-forward，a642d72），worktree 已清理，分支 D-003-swe-1034 已刪除

**變更摘要：**
1. `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`（互動迴圈）
   - stdin `read_line` 回 `Ok(0)`（EOF）：印 `Goodbye!` 並 `break` 離開互動迴圈，exit 0。
   - `read_line` 回 `Err(e)`：`eprintln!("Error reading input: {}", e)` 後 `std::process::exit(1)`（不再 `continue`，消除同型無限迴圈）。
   - 其餘行為（slash commands、`/exit`、非斜線輸入 `Non-slash input:`、`prompt_suggestions` 預設值）未更動。
2. `oh-my-moda/crates/oh-my-moda-cli/tests/interactive_eof.rs`（新增）
   - `interactive_eof_stdin_null_exits_zero`：stdin=/dev/null → 10 秒內退出、exit 0、輸出 < 10000 bytes、`Suggestions:` 出現 0 次。
   - `interactive_eof_after_help_exits_zero`：stdin 寫入 `/help\n` 後關閉 → exit 0、輸出 < 10000 bytes。

**驗證結果（merged main，a642d72 實測）：**
- `cargo build --workspace`：成功（僅既有 warnings）。
- `cargo test --workspace`：全 workspace 0 failed（含新增 2 條整合測試）。
- 冒煙（timeout 10 包覆）：
  - `printf '/help\n' | ommd --interactive 2>&1 | wc -c` → `774`（< 10000）
  - `printf '/help\n' | ommd --interactive >/dev/null 2>&1; echo $?` → `0`
  - `ommd --interactive </dev/null >/dev/null 2>&1; echo $?` → `0`
- 事故根因（2026-12-04，5.4 GB 輸出致主機 OOM）修正：EOF 必離開迴圈。

**報告：**
- 測試報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/D-003.md
- QA 報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/D-003.md

**請執行：**
1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh D-003`
2. 回報：腳本最後 15 行真實輸出，最後一行必須是 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`；並通知 lead（wD:pT）。
3. FAIL 時：舊版自動保留為 `~/.cargo/bin/<執行檔>.prev`；執行 `deploy-ommd.sh --rollback` 確認回退，再以 `handoff/D-003-deploy-fail.md` 退回 lead。
