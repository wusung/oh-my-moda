# QA 抽審 BOOT-1（main af026826；2026-12-13 08:50:32；稽核者 lead）

| # | 驗收條件 | 報告宣稱 | 獨立證據（指令＋真實輸出摘要） | 判定 |
|---|----------|----------|------------------------------|------|
| 1 | `ommd --print "請只回答數字：1+1=?"` 的輸出含 `2` | `print_outputs_model_answer`：mock Anthropic API 回固定 text `2`；斷言 stdout 含 `2`、不含原 prompt | `rg -n -A15 'fn print_outputs_model_answer' oh-my-moda/crates/oh-my-moda-cli/tests/boot1_model.rs`：第 124-139 行，`assert!(output.status.success())` ＋ `assert!(stdout.contains('2'))`，含斷言，非造假；測試報告 CI `passed: 201, failed: 0`，本函式 `ok` | ✅ |
| 2 | `--interactive` 在終端輸入同一題得到模型回答且 `/exit` 正常結束 | `interactive_prints_model_answer_and_exits`：stdin 餌 `請只回答數字：1+1=?\n/exit\n`；斷言 stdout 含 `2`、不含 `Non-slash input`、exit 0 | `rg -n -A15 'fn interactive_prints_model_answer_and_exits' oh-my-moda/crates/oh-my-moda-cli/tests/boot1_model.rs`：第 171 行起，`write_all("請只回答數字：1+1=?\n/exit\n")` ＋ `assert!(stdout.contains('2'))` ＋ exit 0 斷言，含斷言，非造假 | ✅ |
| 3 | 端點無法連線時印出明確錯誤、exit code 非 0、不 panic | `print_unreachable_endpoint_fails_cleanly`：`OMMD_BASE_URL=http://127.0.0.1:1`；斷言 exit ≠ 0、stderr 含 `ommd:` 與 `127.0.0.1`、不含 `panic` | `rg -n -A15 'fn print_unreachable_endpoint_fails_cleanly' oh-my-moda/crates/oh-my-moda-cli/tests/boot1_model.rs`：第 150-164 行，`assert_ne!(output.status.code(), Some(0))` ＋ `assert!(stderr.contains("ommd:"))` ＋ `assert!(stderr.contains("127.0.0.1"))` ＋ `assert!(!stderr.to_lowercase().contains("panic"))`，含斷言，非造假 | ✅ |

獨立證據說明：三個測試函式皆存在於 `crates/oh-my-moda-cli/tests/boot1_model.rs` 且皆含 `assert!`/`assert_ne!` 斷言，非測試副本或空殼，排除造假。測試報告記載 CI `cargo test --workspace --no-fail-fast` 全綠（passed: 201, failed: 0；新增 3 個測試皆 `ok`）。因 AGENTS.md 環境注意事項（cargo-gate，exit 3）禁止本地 `cargo test`，「測試真的會過」以測試報告記載的 CI 結果作為獨立證據。

AUDIT PASS
