**Task ID:** D-184
**PR:** #697 https://github.com/wusung/oh-my-moda/pull/697
**分支：** D-184-swe-20262305
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-184-swe-20262305
**Head：** cbb3a6714090582e2b69ee645ced63acfe164bee
**標題：** D-184: 核准提示顯示 MCP、webfetch 與其他工具的完整參數
**開立：** task_pr.py 2026-12-23 12:17:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**兩張 PR 中的第 1 張**（REQ-307）。`write`、`edit` 仍只顯示路徑，由第 2 張處理。

## 改了什麼
- 核准提示顯示實際會執行的內容：`webfetch` 的主機、完整網址與 `prompt`，MCP 工具的全部參數與說明，其他工具的全部參數。
- 顯示的是執行時的值：併入全域參數後的結果、解析後的網址、展開 `~/` 與 `..` 後的路徑。
- 單一值超過 1,000 行時省略中間。提示超過畫面高度、超過 1,500 行或有省略時，問題前各有一行說明。
- 值、鍵與工具說明無法冒充另一個參數或提示：續行縮排較深，特殊的鍵加引號。
- 一般詢問與分類器失敗後的詢問改用同一個函式。

## 沒有改變
- 規則比對、分類器輸入、`--permission-prompt-tool` 收到的 `input`。
- 拒絕訊息、stderr 與 log 仍是簡短摘要，不含新顯示的參數值。
- 未超過畫面高度的 `bash` 提示逐字相同。

## 審查時請留意
- 依 REQ，提示不遮蔽金鑰（對標 Claude Code）。
- `notebook_edit`、`websearch` 目前沒有註冊，子代理也沒有 MCP 工具；這兩處改用其他工具做端到端測試。

## 測試
- 新增 `d184_approval_prompt`（PTY，18 項）與 `approval_prompt` 單元測試，全部通過。
- 併 main 前 workspace 測試 2,881 項通過，1 項失敗（已知偶發，單獨跑通過）。
- 併 main 後重跑 agent、cli：`d180` 的 `path_prompts_are_safe` 失敗一次，原因是測試讀到轉圈動畫；重跑 6 次都通過，本 PR 沒有改那條路徑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #697 2fb7514c40d9b625a92686a4b65eeef98db5ed00（pr_merge.py）
