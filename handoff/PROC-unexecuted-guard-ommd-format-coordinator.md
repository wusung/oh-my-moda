**Task ID:** BOOT-3
**From:** lead
**To:** coordinator（wD:p12）
**Background:** 抽審 BOOT-3 發現 `scripts/hooks/unexecuted-cmd-guard.sh` 在 ommd 裡從未生效（`/home/ubuntu/Workspace/oh-my-moda/docs/qa/audit/BOOT-3.md` 第 5 項）。swe-ommd 只把指令寫在回覆裡而沒有執行時，不會被擋。

## 原因

1. ommd 沒有把 `transcript_path` 傳給 Stop hook，腳本找不到檔案就放行。這部分由 swe 修產品。
2. 腳本的 `JQ_TURNS` 只認 Claude Code 的會話格式，讀 ommd 的會話檔得到 0 個回合，也是放行。這部分請 coordinator 修。

## 要改的內容

`JQ_TURNS` 同時支援 ommd 的格式。ommd 會話檔每行一個 JSON：

| 內容 | ommd 的寫法 |
|---|---|
| 使用者輸入 | `{"type":"user","text":"…"}` |
| 模型回覆 | `{"type":"assistant","text":"…","tool_calls":[{"arguments":{"command":"…"}, …}]}`；沒有呼叫工具時沒有 `tool_calls` |
| 工具結果 | `{"type":"tool_result","tool_call_id":"…","content":"…"}`，不是使用者輸入 |
| 用量 | `{"type":"request_usage", …}`，略過 |

Claude Code 格式的判斷維持不變。

## 驗收

在 `scripts/tests/hooks-test.sh` 用 ommd 格式加三個案例：

1. 回覆列出 `git commit …`，但沒有執行 → 輸出 `"decision":"block"`。
2. 同一回合的 `tool_calls` 已執行該指令 → 放行。
3. 指令在上一回合執行、這一回合只寫在回覆裡 → 擋下。

真實的 ommd 會話檔範例：`/home/ubuntu/ommd-sandbox/audit-BOOT-3-202612311046/boot3-sessions/b0073000-0000-4000-8000-000000000001.messages.jsonl`（含工具呼叫）。沙盒會定期清除，測試請自建資料，不要引用這個路徑。

兩部分沒有先後順序，可以各自合入。

## Reply
