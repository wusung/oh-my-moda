**Task ID:** SA-347
**PR:** #974 https://github.com/wusung/oh-my-moda/pull/974
**分支：** SA-347-swe-20262614
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262614
**Head：** eaba13f86bba42c3c6b44792305483567e5d4467
**標題：** SA-347: 上下文超限時壓縮並重送一次
**開立：** task_pr.py 2026-12-29 18:25:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-347 批次 3：上下文超限後壓縮並重送一次；`/goal` 共用判斷（REQ-310）

## 行為變更

主請求因上下文超限被端點拒絕時（400 `prompt is too long` / `context_length_exceeded` / LiteLLM `ContextWindowExceededError`），不直接結束回合，而是先壓縮舊對話再重送一次：

- 壓縮後重送成功：回合繼續，新訊息逐字出現恰好 1 次，舊對話被摘要取代。
- 重送仍超限：`Prompt is too long · compacted as far as it can go, but the request is still about <N>k tokens, over the <M>k context limit`；端點沒回傳 token 數時改為 `…, but the request is still over the context limit`。
- 自動壓縮關閉：互動顯示 `Context limit reached · /compact or /clear to continue`（`/compact` 也停用時改 `/clear to continue`），`-p` 顯示 `Prompt is too long`，退出碼 1。
- 沒有可壓縮的舊對話：`Prompt is too long · nothing to compact: most of the request is the conversation itself`；系統提示與工具佔大多數時結尾為 `the system prompt and tools`。
- 斷線保留的內容（`preserved_output_of` 為 Some）不壓縮，原樣回傳。
- 收尾請求與摘要請求不走此流程；同一回合可重複走，反覆由 `Autocompact is thrashing` 停止。

## goal 共用判斷

`classify_error` 先用 `is_overflow_text`，上下文超限一律 `Unrecoverable`；補 `context limit reached`、`could not be reduced below the context limit`、`autocompact is thrashing`。goal 執行中超限先壓縮並重送，成功就繼續；只有無法恢復或自動壓縮關閉時才清除 goal，不進入 3 次重試。

## 未涵蓋（批次 4～7，不做）

畫面、Esc、排隊、技能與待辦附回、hook、子代理壓縮、備援模型略過小窗口。

## 測試結果（全部 GitHub QUICK PASS）

- `oh-my-moda-agent --lib overflow_retry`：2 passed，run 52491858854
- `oh-my-moda-cli sa347_`：53 passed，run 52494705671（顯示 cancelled，但取消發生在測試結束後，結果有效）
- `oh-my-moda-agent --lib history`：61 passed，run 52492430093
- `oh-my-moda-agent --lib goal`：26 passed，run 52494450985
- `oh-my-moda-cli d316_`：10 passed，run 52495057592
- `oh-my-moda-cli resume`：71 passed，run 52495394768
- `oh-my-moda-cli goal`：10 passed，run 52495739000

## commits（main..HEAD）

```
3322be4cd SA-347: 使用說明移到根目錄正本
b42d0584c SA-347: 文件
b3078d830 SA-347: 補齊 goal 與互動模式的超限測試
75da76c2c SA-347: goal 遇到無法恢復的超限時清除
ba7f53184 SA-347: 修正 t8 與 t11 測試斷言
ed6525cbf SA-347: 上下文超限時壓縮並重送一次
48bb51a8d SA-347: 依訊息區塊檢查工具呼叫與結果
6940b9ec6 SA-347: 修正超限重送的整合測試
848120386 SA-347: 超限重送的整合測試
bf7923de5 SA-347: 補齊壓縮紀錄的測試
e1e43303c SA-347: 壓縮紀錄可保留尚未回答的訊息
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #974 e890e156df6aab0a2ae1b9094096aef2a860c6d1（pr_merge.py）
