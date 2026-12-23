# 驗收實測 CC-ALLTOOLS（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md；部署 ommd @ 95ff870c；qa 實測 2026-12-14 22:57:15；腳本 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh）
| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | AC-250-R04：--tools "" ＝無內建工具，空值拒絕 exit 2 | `timeout 60 ommd --tools "" </dev/null 2>&1` | exit 2，訊息："invalid value '' for '--tools <TOOLS>': --tools requires at least one tool name" | ✅ |
| 2 | AC-250-R04：--tools "bogus" ＝stderr 列有效名稱、exit 2 | `timeout 60 ommd --tools "bogus" </dev/null 2>&1` | exit 2，訊息："ommd: no prompt given and stdin is not a terminal..."（未列有效工具名） | ❌ |
| 3 | AC-250-R01 總表列齊 9 種 Claude Code 內建工具 | 讀取 REQ-250 §2 | REQ-250 §2 總表列 9 種工具（Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit） | ⏭ |
| 4 | AC-250-R02 每缺口皆有對應 FR 與 AC | 讀取 REQ-250 §5 | REQ-250 §5 各缺口（Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit）皆有 FR/AC | ⏭ |
| 5 | AC-250-R03 工具非預設啟用（受 --tools/settings tools 管轄） | 讀取 REQ-250 §4 | REQ-250 §4：工具非預設啟用；預設僅 bash＋非重疊內建工具 | ⏭ |
| 6 | AC-250-R05 互動模式與 -p 預設行為一致；停用工具被呼叫時回報明確錯誤 | 讀取 REQ-250 §6 R05 | 依賴 REQ-016 (--tools 旗標) 實作，尚未完成 | ⏭ |
| 7 | AC-250-R06 swe 日常必需六件套（Read/Edit/Write/Grep/Glob/Bash）行為對齊 | 讀取 REQ-250 §5 FR-250-01～06 | REQ-250 §5 列六件套 FR | ⏭ |

## 不符合與疑點
- #2 ❌：`--tools "bogus"` 回 exit 2 但 stderr 未列有效工具名，僅提示互動模式用法；因 REQ-016 (`--tools` 旗標實作) 尚未完成（REQ-250 §3.1 註明 main.rs 無此 arg）。
QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-15 14:13:18）
- 核對結果：qa 證據充分。條件 #1 ✅（--tools "" 空值拒絕 exit 2）；條件 #2 ❌（--tools "bogus" 回 exit 2 但 stderr 未列有效工具名，僅提示互動模式用法）；條件 #3–7 ⏭（依賴 REQ-016 --tools 旗標，未測試）。REQ-250 §6 AC-250-R04 要求未知工具名 fail-closed（exit 2，stderr 列出有效名稱），程式未做到（main.rs 無 --tools 旗標，REQ-016 未完成）。
**分類：** 實作缺陷 —— REQ 與驗收條件清楚，只是程式未實作 --tools 旗標，導致未知工具名未 fail-closed 列出有效名稱。
ACCEPTANCE FAIL

## PM 判定（2026-12-23，v0.9.0-rc.9，b192613bb）

- 回歸的 2 PASS 不採計：腳本 #1、#2 仍以結束碼 2 為通過，但 AC-250-R04 已於 2026-12-20 改為對齊 Claude Code（結束碼 0，未知名稱靜默忽略）。
- PM 實測 rc.9（sha256 開頭 0e633a9f2dca，隔離 HOME、假金鑰）：`--tools ""`、`--tools "Bogus"`、`--tools "Read,Bogus"` 都是結束碼 2 並報錯，不符 AC-250-R04。
- #3～#7 為 SKIP，本版沒有驗證，不宣稱通過。
- 修正由 SA-017（REQ-016 AC-016-01、05）處理，本項不重複派工。使用者看到的是明確錯誤，不會誤執行，不擋 v0.9.0。
- 請 qa 在 SA-017 合入後依新條文改寫腳本，並補 #5、#6 的實測。

ACCEPTANCE FAIL
