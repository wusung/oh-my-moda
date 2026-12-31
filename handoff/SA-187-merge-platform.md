**Task ID:** SA-187
**PR:** #1106 https://github.com/wusung/oh-my-moda/pull/1106
**分支：** SA-187-swe-20262780
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-20262780
**Head：** cc17f7d539cb6fc7b3c20ece2f75cab2c80e460d
**標題：** 互動模式新增 AskUserQuestion，模型可以向使用者提問
**開立：** task_pr.py 2026-12-31 22:53:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-187
**分支:** SA-187-swe-20262780

## 內容

互動模式的主會話提供 `AskUserQuestion`（REQ-187 第 1 段）：模型一次可以問 1～4 題，使用者用鍵盤選擇或自己輸入，答案送回模型。

- 說明、參數定義、按鍵與結果文字以 Claude Code 2.1.357 實測為準，紀錄在 `docs/architecture/SA-187/`。
- 不需要權限核准，計畫模式也能使用；`permissions.deny` 與 hook 的 `matcher` 都認得這個名稱。
- Esc、Ctrl+C 與審閱頁的 `Cancel` 會中斷這一回合，不送出答案。
- 模型的文字會轉換並折行，不能送出控制碼，也不能冒充選項。

| 與 REQ-187 不同 | 理由 |
|---|---|
| 工具結果是純文字，不是 JSON | 與 Claude Code 相同 |
| `-p` 不提供這個工具；模型硬呼叫時回 `No such tool available` | 與 `EnterPlanMode` 相同 |

## 還沒做

`askUserQuestionTimeout`、子代理提問、notes、選項預覽、`ctrl+g` 開編輯器、作答後改印摘要。

## 測試

Commit `cc17f7d53`：

- oh-my-moda-agent `--lib`：1715 項通過（run 52980969834）
- oh-my-moda-config `--lib`：1329 項通過（run 52981279252）
- oh-my-moda-ui `--lib`：115 項通過（run 52981588908）
- oh-my-moda-cli `sa187_`：9 項通過（run 52981727295）
- oh-my-moda-cli `sa178_`：8 項通過（run 52982023213）
- oh-my-moda-cli `sa017_`：24 項通過（run 52982327739）
- oh-my-moda-cli `d084_`：11 項通過（run 52982661338）
- oh-my-moda-cli `d095_`：16 項通過（run 52982974509）
- oh-my-moda-cli `d176_`：5 項通過（run 52984027530）
- oh-my-moda-cli `d313_`：7 項通過（run 52984486590）
- oh-my-moda-cli `sa202_`：1 項通過（run 52984814993）
- oh-my-moda-agent `d065_`：3 項通過（run 52985199570）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1106 69fce7ede3e54333a528bc7bc2cfee10064b4557（pr_merge.py）
