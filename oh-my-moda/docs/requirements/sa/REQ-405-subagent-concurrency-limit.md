# REQ-405：同時執行的子代理上限（SA-419）

- 來源：doc-gaps G5。文件：https://code.claude.com/docs/en/sub-agents#concurrent-subagent-limit 、https://code.claude.com/docs/en/env-vars （`CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`：「Accepts a positive whole number in plain digits and ignores anything else」）。
- 實測：CC 2.1.358，bwrap 斷網＋loopback stub，`-p`，同一回覆多個 `Agent` 呼叫。探針與輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-418/`（`probe.py`、`out/limit.txt`）。

## CC 實測

| 情境 | 結果 |
|---|---|
| 未設、記憶體 30 GB、70 個呼叫（前景、背景） | 啟動 64，其餘 6 個立即回工具錯誤 |
| 上限 2、5 個呼叫 | 啟動 2，3 個回錯誤（不排隊） |
| 上限 2、子代理再派 3 個 | 巢狀子代理計入同一上限：只啟動 1 |
| 值 `0`、`-1`、`abc`、`1.5` | 忽略（用預設） |
| 值 ` 2 `、`+2` | 採用 2（比文件「plain digits」寬） |
| `settings.json` 的 `env` | 生效 |

錯誤全文：

```
Concurrent subagent limit reached: <N> are already running, so this one has not started. Launch it again once one you started has finished, without asking the user first. If one of yours is still running, you'll be notified when it finishes, so don't retry, sleep or poll until then. If you haven't started any, do not retry. If the user stops all of yours, ask before you go on. The user can raise the limit with CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS.
```

文件另載〔文，未實測〕：記憶體 ≤ 4 GB 預設 32；`/subtask` fork 與恢復的子代理計入但不被擋；ultracode 會話豁免；workflow agent 與 agent team teammate 不計入。

## ommd 現況

- 沒有同時上限；只有巢狀深度上限（`crates/oh-my-moda-agent/src/tool/agent/depth.rs`，main 3031fca4d）。
- 同一回覆的工具呼叫依序執行（`crates/oh-my-moda-agent/src/loop_/streaming.rs:87` 的 `for` 迴圈），`Agent` 只有前景；目前同時執行數只等於巢狀深度。
- 上限要有作用，需 SA-328（`Agent` 並行執行）或 SA-428（背景執行）。

## 功能需求

- FR-405-01：以整個會話為單位計算執行中的子代理（含巢狀、前景、背景）；結束（完成、失敗、中斷、被停止）即釋放。
- FR-405-02：預設上限：實體記憶體大於 4 GB 為 64，否則 32；讀不到記憶體時 32。
- FR-405-03：`CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` 覆寫；去除前後空白後為正整數（可帶 `+`）才採用，其他值忽略。settings 的 `env` 生效。
- FR-405-04：超限的呼叫不啟動、不排隊，回工具錯誤（上列全文）；不觸發 `SubagentStart`。
- FR-405-05：恢復的子代理計入但不被擋；workflow agent、team teammate 不計入。ultracode 豁免。
- FR-405-06：用量判定與啟動為原子操作，並行啟動不得超限。

## 驗收條件

（需 SA-328 或 SA-428）

- AC-405-01：上限 2、一次派 5 個 → 同時最多 2 個子代理請求到達 stub，另 3 個結果為上列錯誤。對照：未設 → 5 個全啟動。
- AC-405-02：上限 2，子代理再派 3 個 → 只有 1 個啟動。
- AC-405-03：第一批全部結束後再派 → 可啟動。
- AC-405-04：值 `abc`、`0` → 視同未設。
- AC-405-05：子代理失敗或被中斷後名額釋放。
- AC-405-06：`docs/usage.md` 列出該環境變數與預設值。

## 相依與待決

- 前置：SA-328 或 SA-428（任一合入後本項才有可觀察行為）。REQ-300、REQ-403。

| # | 問題 | 預設做法 |
|---|---|---|
| OQ-405-1 | 是否併入 SA-328／SA-428 的批次實作 | 併入先完成者，避免先放開並行後無上限 |

## 未實測

≤ 4 GB 預設值、互動模式、fork、恢復、ultracode、workflow 的計算方式。
