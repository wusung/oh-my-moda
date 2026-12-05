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
