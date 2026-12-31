**Task ID:** SA-365
**PR:** #1078 https://github.com/wusung/oh-my-moda/pull/1078
**分支：** SA-365-swe-20262738
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262738
**Head：** 83ec3fb56db39901344550e4e765a5148f81728d
**標題：** 自訂供應商支援 OpenAI Responses API
**開立：** task_pr.py 2026-12-31 14:10:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
自訂供應商可以使用 OpenAI Responses API：在 `providers.<id>` 設定 `"api": "responses"`。

依據：REQ-323 第 2 批（FR-323-32～39、AC-323-34／35）。

## 行為

- `api` 可用值是 `chat-completions` 與 `responses`；其他值會停用該供應商並說明可用值，訊息不印出使用者寫的內容。
- 沒有寫 `api` 時，主機是 `api.openai.com` 用 `responses`，其他用 `chat-completions`。
- 請求固定帶 `store: false`，不使用 `previous_response_id`，每次送出完整對話。
- 端點回傳的加密推理內容存在會話紀錄，只送回給產生它的同一個供應商與模型；換模型、換供應商或壓縮之後不再送出，輸出與 stream-json 也不會出現。
- 模型標明支援推理，而且使用者開啟 thinking 時，才要求推理摘要；`MAX_THINKING_TOKENS=0` 會關閉。
- 工具呼叫在回應完成後才執行；回應因長度上限中止時不執行。

## 升級影響

`baseURL` 指向 `api.openai.com` 且沒有寫 `api` 的供應商，會從 Chat Completions 改為 Responses。要維持原本的協定，設定 `"api": "chat-completions"`。

## 測試

Commit `83ec3fb56`：

- oh-my-moda-cli `sa365_`：21 項通過（run 52912118721）
- oh-my-moda-cli `d330_`：27 項通過（run 52912361349）
- oh-my-moda-config `--lib`：1269 項通過（run 52912631095）
- oh-my-moda-model `--lib`：198 項通過（run 52912906901）
- oh-my-moda-model `sa365_`：42 項通過（run 52913067720）
- oh-my-moda-agent `--lib`：1550 項通過（run 52913231421）
- oh-my-moda-agent `subagent`：52 項通過（run 52913503952）

測試資料取自 OpenAI 官方文件的範例事件，以本機假伺服器回放。沒有對真正的 OpenAI 端點實測。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1078 b34ebb721294100111fef063eebe466006da395e（pr_merge.py）
