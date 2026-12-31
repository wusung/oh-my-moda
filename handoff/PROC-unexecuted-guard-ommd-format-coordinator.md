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

**Done：** `unexecuted-cmd-guard.sh` `JQ_TURNS` 已加入 ommd 每行 JSON 會話檔正規化層（`map(...)`），將 ommd user/assistant（含僅有 `text`、無 `tool_calls`）轉為 Claude Code 形狀；`hooks-test.sh` 補 3 個 ommd 驗收案例（回覆列出 git commit 未執行→block；同一回合 tool_calls 已執行→放行；上一回合已執行、本回合只寫回覆→擋下）。`bash scripts/tests/hooks-test.sh`：`unexecuted-cmd-guard 25／0／0`，三個 ommd 案例皆 PASS；全套 793 通過／2 既有無關失敗（backlog-check rc=127，非本改動）。

已建立 PR worktree `pr/unexecuted-cmd-guard-ommd`、分支 `pr/unexecuted-cmd-guard-ommd`、commit `46ed1b26b`，說明檔 `/tmp/claude-1000/pr-unexecuted-cmd-guard-ommd.md`。`pr-open.sh` 受 `git-guard.sh` 第 148 行攔截（本 session `ANTHROPIC_BASE_URL=http://127.0.0.1:4000` 固定為 agent session），需以 plain `claude` 在終端機執行：

    bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/unexecuted-cmd-guard-ommd "hook: unexecuted-cmd-guard 支援 ommd 每行 JSON 會話檔格式" /tmp/claude-1000/pr-unexecuted-cmd-guard-ommd.md

產品端（`transcript_path` 傳入）由 lead 派 swe 修，不在此 PR。
