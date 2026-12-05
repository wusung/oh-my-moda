# 測試報告：BOOT-1（BOOT-1-default-interactive）ommd 預設互動

## 測試環境
- 分支：`BOOT-1-default-interactive-swe-1056`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-default-interactive-swe-1056`
- 基底：`00f3d48`（develop，含 BOOT-1、BOOT-1b）
- 日期：2026-12-05

## 實作摘要
- `ommd`（無參數、stdin 為 TTY）→ 進入互動模式（不再印 `Hello, moda!`）。
- `ommd "<問題>"` → 進入互動模式，`<問題>`（positional `PROMPT...`，多個 token 以空白連接）作為第一句自動送出（等同使用者輸入後送出），模型回答後留在互動迴圈。
- `ommd </dev/null`（或任何非 TTY stdin、無 prompt、未給 `--interactive`）→ stderr 印出 `ommd: no prompt given and stdin is not a terminal; ...`，exit 2。
- `--print` 行為不變（BOOT-1）。
- `--interactive` 保留為 deprecated alias（help 標示 `Deprecated: interactive mode is now the default. Kept as an alias (Claude Code parity)`），行為＝預設互動入口。
- Usage 顯示 `ommd`：`#[command(bin_name = "ommd", ...)]`；`--version` 輸出不變（`oh-my-moda-cli 0.1.0`，REQ-059 測試不受影響）。
- `--disable-slash-commands` 的既有守衛（禁止搭配互動模式，exit 2）現在涵蓋預設互動路徑（原本只擋 `--interactive`）。
- EOF（Ctrl+D）與 `/exit` 行為不變。

## 自動化測試
- `cargo test --workspace --no-fail-fast`：
  - 一般環境：**224 passed / 0 failed**
  - 乾淨環境（`env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u MODA_API_KEY -u ANTHROPIC_MODEL`）：**224 passed / 0 failed**
- 新增 `crates/oh-my-moda-cli/tests/boot1_default_interactive.rs`（4 個測試，全走 TcpListener mock，零真實網路）：

| 測試 | 對應 AC | 內容 |
|------|---------|------|
| `bare_ommd_non_tty_exits_2` | AC2 | 非 TTY stdin、無參數 → exit 2，stderr 含 "not a terminal"，不 panic |
| `positional_prompt_enters_interactive_and_answers` | AC1/AC5 | stdin 餵 `/exit`：模型回答 `2`、stdout 回顯問題、印 `Goodbye!`、exit 0；捕獲的 `/v1/messages` body 第一則訊息含 positional prompt |
| `print_flag_still_works` | AC3 | `--print "請只回答數字：1+1=?"` → exit 0、stdout 含 `2`、恰一次 /v1/messages |
| `help_shows_ommd_usage` | AC4 | `--help` → exit 0，stdout 含 `Usage: ommd` |

既有測試調整：無。`interactive_eof.rs`、`boot1_model.rs`、`boot1b_model.rs` 皆以 `--interactive` 驅動，deprecated alias 保留後全綠。

## 真實端點 smoke（http://127.0.0.1:4000；僅模型名，無 token）

### AC1：pty 下 `ommd "請只回答數字：1+1=？"`（`script -qec` 配 `printf '/exit\n'`）
```
Starting interactive session. Type /help for available commands.
> 請只回答數字：1+1=？
2
> Goodbye!
```
exit=0。模型回答 `2`，回答後停在互動迴圈，`/exit` 正常結束。

### 裸 `ommd`（pty）
```
$ printf '/exit\n' | timeout 30 script -qec "./target/debug/ommd" /dev/null
Starting interactive session. Type /help for available commands.
> Goodbye!
```
exit=0。

### AC2：`ommd </dev/null`
```
ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print "<prompt>" for non-interactive output
```
exit=2。

### AC3：`ommd --print "請只回答數字：1+1=?"`
```
2
```
exit=0。

### AC4：`ommd --help`（節錄）
```
Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]
  [PROMPT]...  Initial prompt for interactive mode: sent as the first message (e.g. ommd "your question")
      --interactive
          Deprecated: interactive mode is now the default. Kept as an alias (Claude Code parity)
```

## 失敗與修正紀錄
- 初版以 `#[command(name = "ommd")]` 讓 Usage 顯示 `ommd`，但 clap 的 `--version` 輸出隨之變為 `ommd 0.1.0`，導致 REQ-059 的 4 個 `version_flag_*` 測試失敗 → 改為 `bin_name = "ommd"`（Usage 改顯示 `ommd`、`--version` 維持 `oh-my-moda-cli 0.1.0`），全套件恢復全綠。
- 實作中曾把預設互動路徑的 `--disable-slash-commands` 守衛遺留在 `--interactive` 限定分支；已移入統一互動分支（行為與舊 `--interactive` 守衛一致）。

## 範圍外確認
- BOOT-1b（`--model`/`--list-models`/`/model`）與 SA-056 session 行為未改動；`--interactive` 僅改 help 文案。
- 未動 README（PM 管）。
