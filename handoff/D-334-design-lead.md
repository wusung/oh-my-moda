**Task ID:** D-334（代號以 pm 登錄為準）
**標題：** 對話紀錄 `~/.moda/sessions/<id>.messages.jsonl` 每筆寫入時間戳
**來源：** 使用者 2026-12-30 核准。Claude Code 的紀錄每筆都有 `timestamp`，屬對齊缺口；目的是能逐筆量測工具耗時。
**用途：** 本檔是設計，派工單由 lead 在有名額時另開。

## 現況（已讀程式確認，路徑在 `oh-my-moda/crates/oh-my-moda-agent/src/` 之下）

- 寫入點：`history.rs` 的 `HistoryRecorder::record`（user、tool_result、injected）與 `record_assistant`（assistant）、`history/request_usage.rs`（`request_usage` 行）、`history/compaction.rs` 的 `commit_compaction`（`compact_boundary`、`compact_summary` 兩行）、`record_raw`（goal 事件，已有自己的 `timestamp`，單位是 unix 秒）。
- 讀取：`HistoryEntry` 沒有 `deny_unknown_fields`，多一個欄位不影響舊程式讀新檔。`copy_conversation_lines` 逐行照抄原文。

## 規則

1. 格式：`"timestamp":"2026-12-30T09:35:10.123Z"`（UTC、毫秒、`Z` 結尾），與 Claude Code 相同。
2. user、injected、assistant、tool_result、`request_usage`、`compact_boundary`、`compact_summary` 每行都寫。goal 事件維持原樣：它的 `timestamp` 是數字，還原時要用，不可改型別。
3. 時間是**這一筆完成的時間**：assistant 為回應收完時；tool_result 為**該工具結束時**。一次有多個工具時，若結果是全部做完才一起寫入，先把每個工具結束的時間記下來再寫，不能都用寫入時間。
4. 只加在檔案的行，不加進 `HistoryEntry`。記憶體中的歷史、送給模型的內容、`stream-json` 輸出都不變（否則會影響提示快取）。
5. 新欄位放在行尾，既有欄位的順序不變（部分驗收腳本以 grep 比對 `{"type":"user","text":…`）。`record` 用一個 `#[serde(flatten)]` 的包裝結構寫出。
6. 恢復會話不改寫舊行。`--fork-session` 複製的行保留原本的時間戳。舊檔沒有時間戳時照常讀取。

## 測試

| # | 情境 | 預期 |
|---|---|---|
| 1 | 單元：各種行寫入 | 每行都有可解析的 `timestamp`，順序不遞減；讀回的 `HistoryEntry` 與寫入前相等 |
| 2 | 單元：goal 事件 | `timestamp` 仍是數字，能還原 |
| 3 | 單元：沒有時間戳的舊檔 | 內容完整讀回 |
| 4 | 整合：模型呼叫 bash `sleep 1` | tool_result 與前一筆 assistant 的時間差在 1～10 秒 |
| 5 | 整合：同一回應呼叫兩個工具，第一個立即結束、第二個 `sleep 2` | 兩筆 tool_result 的時間差至少 1.5 秒 |
| 6 | 整合：`--resume` 後再問一次；`--fork-session` | 舊行逐字不變；新檔的舊行保留原時間戳 |
| 7 | 整合：有時間戳與手動刪除時間戳的同一份紀錄各恢復一次 | 送給模型的請求內容相同 |

## 流程腳本（不在 swe 範圍）

`scripts/py/work_time.py` 改用時間戳計算 ommd 的模型與工具耗時，由 **coordinator** 修改（流程腳本），等含本任務的 ommd 版本部署後再做。舊紀錄沒有時間戳，仍用現在的算法；兩種算法的結果要分開標示，不可混在同一欄比較。

## Reply

### 結案（lead，2026-12-30）

**Done：** 設計已由 /home/ubuntu/Workspace/oh-my-moda/handoff/D-334-swe-20262703.md 實作，PR #1042 合入 main（`f83617562c53`），報告 docs/test-reports/D-334.md。D-334 維持 In Progress，等 v0.12.0 候選版驗收。`scripts/py/work_time.py` 改用時間戳由 coordinator 在部署後處理。

### 部署後核對（lead，2026-12-30 19:43）

部署版 f83617562 已含 D-334。實測 ~/.moda/sessions/*.messages.jsonl：換版前的行沒有 timestamp，換版後的第一行（user）有，格式為 UTC、毫秒、Z 結尾。scripts/py/work_time.py 可以改用時間戳，由 coordinator 處理：舊紀錄仍用現在的算法，兩種算法的結果分開標示；goal 事件的 timestamp 是數字，要另外處理。

### coordinator 處理（2026-12-30）

scripts/py/work_time.py 已改用 messages.jsonl 的 timestamp 欄位計算 ommd 模型與工具耗時，PR #1046（分支 D-334-work-time，commit fc56dfa01）已開立：
- epoch() 支援數字 timestamp（goal 事件）與 ISO 字串
- 自動偵測是否有 timestamp：有則用相鄰間隔算法（assistant→模型、tool_result→工具），無則用舊算法（api_duration_ms＋patrol.log overlap）
- 新增 ts_method 欄位（timestamp／legacy／mixed），兩種算法結果分開標示，不可混在同一欄比較
- report() 表頭新增「算法」欄，按 ts_method 分組顯示；--list 同樣輸出 ts_method
- 語法檢查通過，collect/report 均正常執行（WORK-TIME OK）

**結案：** work_time.py 時間戳耗時算法已完成，PR #1046 等待推進器 10b-pr 開 review 審查，通過後由 pr-merge.sh 合入 main。
