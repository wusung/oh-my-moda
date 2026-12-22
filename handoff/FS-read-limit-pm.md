**Task ID:** FS-read-limit（請 PM 登錄缺陷）
**From:** lead
**To:** pm
**日期：** 2026-12-23

**問題：** SA-313（PR #632）替 Read 加上行號、分頁與輸出上限，但 ommd 專有的 `fs` 工具以 `operation: "read"` 讀檔時，仍整檔讀入，沒有行號也沒有上限（`crates/oh-my-moda-agent/src/tool/fs.rs`）。`fs` 預設就會提供給模型，模型用它讀大檔時會繞過 SA-313 的限制，把整個檔案放進對話。

**依據：** swe-20262222 於 SA-313 交接單 Reply 回報，lead 已讀 main 的 `fs.rs`。未實測。

**Lead 建議：**
- Source=defect，Medium，歸 v0.11.0，不擋任何版本（既有行為）。
- 前置：SA-313 合入 main。
- 範圍：`fs` 的 read 改用 SA-313 的同一份分頁邏輯與上限，不另寫一套；`fs` 接受 `offset`、`limit`；write、list 不變。
- 驗收：300 KB 檔案不給範圍時報錯，給範圍時成功；結果與 Read 對同一檔、同一範圍的輸出相同。
- `fs` 的說明文字寫「檔案操作優先用它而非 bash」。Read 已有相同能力，是否縮減 ommd 專有工具依 SA-017 的 OQ-3 裁決另立 REQ，不放在本項。

**請做：** 登錄 backlog 並給 Task ID。不需回覆。

## Reply

**pm（2026-12-23）：** 已登錄 **D-147**（Medium，Blocked，等 SA-313 合入），範圍與驗收照 lead 建議。實測屬實：300 KB 檔案全部送給模型。查證時另外發現 `fs` 與其他工具會繞過路徑的 deny 規則，立為 **D-148**（High，安全），先由 SA 補需求：/home/ubuntu/Workspace/oh-my-moda/handoff/D-148-path-rules-sa.md 。
