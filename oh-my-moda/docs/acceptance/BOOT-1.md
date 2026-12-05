# 驗收 BOOT-1（handoff/BOOT-pm.md 與 backlog BOOT-1 列；部署 ommd @ fc440fd（deployed.json，2026-12-05 09:56 部署，整合 8d56b5b；BOOT-1 本體隨 8905e03 部署，9f17a34 報告）；2026-12-05 09:59）

範圍：僅驗收 BOOT-1 原始 AC（`ommd --print`／`--interactive` 接通模型、端點故障行為）。BOOT-1 模型可選補充（BOOT-1b，fc440fd）與 PARITY 預設互動補充（開發中）不在本次驗收範圍。
AC 依據：backlog BOOT-1 列（使用者 2026-12-05）與 handoff/BOOT-pm.md；REQ 不存在（Source=user）。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 判定 |
|---|----------|----------|--------------|------|
| 1 | `ommd --print "請只回答數字：1+1=?"` 的輸出含 `2` | `timeout 60 ~/.cargo/bin/ommd --print "請只回答數字：1+1=?" </dev/null` | 輸出 `2`，exit=0 | ✅ |
| 2 | `--interactive` 在終端輸入同一題得到模型回答且 `/exit` 正常結束 | pty 驅動（python pty，`~/.cargo/bin/ommd --interactive`）：輸入 `請只回答數字：1+1=?`，等待回應後輸入 `/exit` | 模型回覆 `2`；`/exit` 後輸出 `Goodbye!`，exit_status=0 | ✅ |
| 3 | 端點無法連線時印出明確錯誤、exit code 非 0、不 panic | `ANTHROPIC_BASE_URL=http://127.0.0.1:9 timeout 30 ~/.cargo/bin/ommd --print "請只回答數字：1+1=?" </dev/null` | 輸出 `ommd: request to 127.0.0.1 failed: error sending request for url (http://127.0.0.1:9/v1/messages)`，exit=1，無 panic | ✅ |

備註：
- AC2 以 pty 互動實測（非 JSON 管線）：首次以非 pty 管線輸入時輸入行為異常（TUI 介面未進入輸入狀態），改用 pty 驅動後模型正常回覆 `2`、`/exit` 正常結束。
- AC3 以 `ANTHROPIC_BASE_URL=http://127.0.0.1:9`（discard port，必不通）實測；確認 ommd 採用環境變數端點。錯誤訊息已明確指出失敗原因與 URL，無 Rust panic。
- 兩次模型呼叫皆經 moda 端點（127.0.0.1:4000）；未讀取或輸出任何金鑰。

ACCEPTANCE PASS

---

## 補充驗收（BOOT-1 預設互動補充，2026-12-05，部署 f1a447a / 10:08，BOOT-1；含 BOOT-1b）

驗收人：PM。依 PARITY-pm.md Scope 1 與 backlog BOOT-1 列（swe-1056 交付；INTEGRATE-5888542 → main dbe9ac4／快照 5888542）。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 判定 |
|---|----------|----------|--------------|------|
| S1 | bare 進入互動模式（非印出 help 退出） | pty 驅動 | 印出 `Starting interactive session. Type /help for available commands.`；輸入問題有模型回覆；`/exit` → `Goodbye!`，exit_status=0 | ✅ |
| S2 | 位置參數作為首句進入互動 | pty 驅動 `ommd "請只回答數字：1+1=?（只回答數字）"` | 互動 session 啟動，模型回答 `2`；`/exit` → Goodbye!，exit_status=0 | ✅ |
| S3 | 非 TTY 下 bare 明確報錯 exit 2 | `timeout 10 ~/.cargo/bin/ommd </dev/null` | `ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print "<prompt>" for non-interactive output`，exit=2 | ✅ |
| S4 | Usage 顯示 `ommd` | `ommd --help` | `Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]` | ✅ |
| S5 | `--print` 語意不變：回答後退出 | `timeout 60 ~/.cargo/bin/ommd --print "請只回答數字：1+1=?" </dev/null` | 輸出 `2`，exit=0（部署 f1a447a） | ✅ |
| S6 | `--interactive` 保留可用 | pty 驅動 `ommd --interactive` | 進入互動，`/exit` → Goodbye!，exit 0（未印 deprecation 警告） | ✅ |
| L1 | BOOT-1b `--list-models` | `ommd --list-models` | `NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it`，exit 0 | ✅ |
| L2 | BOOT-1b `--model <名稱>` | `ommd --model gemma-4-31B-it --print "請只回答兩個字：你好" </dev/null` | 輸出 `你好`，exit=0 | ✅ |

備註：
- `~/.claude/settings.json` 缺 `deny` 欄位之警告為既有環境現象，與本次無關。
- BOOT-1 原驗收（`--print`／`--interactive`／端點故障）對 f1a447a 仍成立（S5 複驗；端點故障行為未變更）。
- 已知缺口（不在本補充範圍，另列裁決）：`-p/--print` 仍為帶值而非 Claude Code 的 boolean＋位置參數（REQ-012 → Redo）；`--output-format` 不存在（FR-012-03 未達成 → Redo）。

ACCEPTANCE PASS（補充）
