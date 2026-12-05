# QA 自審：BOOT-1-default-interactive ommd 預設互動

對照交接單 `handoff/BOOT-1-default-interactive-swe-1056.md` 逐項核對。證據為指令真實輸出或 `path:line`。

## 範圍（Scope 1–8）

| # | 項目 | 結果 | 證據 |
|---|------|------|------|
| 1 | 無參數 + TTY → 互動模式（不再印 `Hello, moda!`） | ✅ | pty smoke：`script -qec ./target/debug/ommd` → 進入互動迴圈、`/exit` 印 `Goodbye!`、exit 0；`rg "Hello, moda"` 全倉無殘留 |
| 2 | `ommd "<問題>"` → 互動模式，問題作為第一句送出，回答後留在迴圈 | ✅ | pty smoke：`ommd '請只回答數字：1+1=？'` → 回 `2`、`/exit` 結束、exit 0；mock 測試 `positional_prompt_enters_interactive_and_answers` 斷言請求 body 含 prompt 且 `/exit` 後印 `Goodbye!` |
| 3 | `--print` 維持 BOOT-1 行為 | ✅ | `--print "請只回答數字：1+1=?"` → `2`、exit 0；既有 `boot1_model.rs`/`boot1b_model.rs` 全綠；新測試 `print_flag_still_works` |
| 4 | Usage 顯示 `ommd` | ✅ | `--help` → `Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]`；`bin_name = "ommd"`；`--version` 維持 `oh-my-moda-cli 0.1.0`（REQ-059 測試全綠） |
| 5 | `--interactive` 保留為 deprecated alias，`--help` 標示；不刪除 | ✅ | 行為邏輯不變（統一互動分支）；help 顯示 `Deprecated: interactive mode is now the default. Kept as an alias (Claude Code parity)`；既有 `--interactive` 測試全綠 |
| 6 | 無參數 + 非 TTY → stderr 明確錯誤、exit 2；TTY → 互動 | ✅ | `ommd </dev/null` → `ommd: no prompt given and stdin is not a terminal; ...`，exit 2（實測）；TTY 路徑見 #1；測試 `bare_ommd_non_tty_exits_2` |
| 7 | EOF（Ctrl+D）與 `/exit` 行為維持不變 | ✅ | 未改動讀取迴圈的 EOF 分支與 `/exit` 處理；pty smoke exit 0 |
| 8 | 不動 BOOT-1b / SA-056 行為；不動 README | ✅ | diff 僅 `main.rs`（dispatch／args／loop 注入）+ 新測試 + 本報告；BOOT-1b 測試全綠；README 未改 |

## Acceptance Criteria（PM 將以已部署執行檔實測）

| AC | 結果 | 證據 |
|----|------|------|
| 1. pty 下 `ommd` 進互動；`ommd "請只回答數字：1+1=?"` 輸出含 `2` | ✅ | 見 test-reports「真實端點 smoke」：pty 輸出含 `2`（回答內容不逐字斷言，僅驗含 2） |
| 2. `ommd </dev/null; echo $?` → exit 2、stderr 明確 | ✅ | 實測 exit=2，訊息見 test-reports |
| 3. `--print` 回歸 | ✅ | 實測 `2`、exit 0；測試全綠 |
| 4. `--help` Usage 含 `ommd` | ✅ | 實測輸出見 test-reports |
| 5. 既有測試更新＋全綠；新測試涵蓋 1/2/3/4 | ✅ | 無既有測試斷言舊 `Hello, moda!` 行為，零既有測試需改；新增 4 個 mock 測試；全套 224/0（一般＋乾淨環境） |
| 6. 真實端點 smoke（pty，僅模型名） | ✅ | `ommd '請只回答數字：1+1=？'` → `2`（見 test-reports）；無 token 出現 |

## 驗證細節

- `cargo test --workspace --no-fail-fast`：一般環境 224 passed / 0 failed；乾淨環境（去 ANTHROPIC_* 與 MODA_API_KEY、ANTHROPIC_MODEL）224 / 0。
- 新測試共 4 個，全部經 `TcpListener` mock（`127.0.0.1:0`），零真實網路。
- `rg "Hello, moda"` 於 `crates/` 無命中。

## 已知決策

- 非 TTY + 無參數 exit 2 的判定使用 `std::io::IsTerminal`；明確給 `--interactive` 或 positional prompt 時不觸發（維持腳本可用 `ommd "..." </dev/null` 的行為：回答後讀 EOF 正常結束）。
- `ommd --disable-slash-commands` 在預設互動路徑同樣 exit 2（守衛自 `--interactive` 分支移入統一互動分支）；`--print` 不受影響。
- clap Usage 中 positional 顯示為 `[PROMPT]... [COMMAND]`（positional 先於 subcommand 宣告），可接受；`--help` 仍列出所有子命令。

## 範圍外確認

- BOOT-1b（`--model` / `--list-models` / `/model`、fallback 鏈）未改動；SA-056 session 邏輯未改動。
- 主 working tree 未觸碰；全程在 `BOOT-1-default-interactive-swe-1056` worktree。
