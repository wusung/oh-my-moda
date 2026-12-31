**Task ID:** SA-346
**PR:** #1105 https://github.com/wusung/oh-my-moda/pull/1105
**分支：** SA-346-swe-20262777
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262777
**Head：** 0bef150b2ce8aa049253a01168e594ec8ff0b811
**標題：** 新增 SessionStart hook，會話開始時附加內容
**開立：** task_pr.py 2026-12-31 21:09:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-346
**分支:** SA-346-swe-20262777

## 內容

新增 `SessionStart` hook（REQ-309 FR-309-17，批次 4 第 1 段）。會話啟動、恢復、`/clear` 或分出時執行，把輸出加入對話，排在使用者的第一則訊息之前。

- `matcher` 比對 `source`：`startup`、`resume`、`clear`、`fork`。
- 恢復會話時再執行一次，模型只收到最近一次的內容。
- 不能擋下會話；exit 2、失敗與逾時只在互動模式顯示原因。
- 互動模式在背景執行，第一則訊息等它完成才送出；等待時按 Esc 會終止 hook，訊息放回輸入列。
- `-p` 每次執行只觸發一次，執行期間可用 SIGINT 中斷。
- 只支援 `command` hook。

`every_loaded_source_warns_with_its_path` 等既有測試原本用 `SessionStart` 當「不支援的事件」，改用其他事件，斷言不變。

## 還沒做

`SessionEnd`；壓縮之後的觸發（`compact`）；`sessionTitle`、`initialUserMessage`、`watchPaths`、`reloadSkills`、`CLAUDE_ENV_FILE`。

## 測試

Commit `0bef150b2`：

- oh-my-moda-hooks `--lib`：238 項通過（run 52968298980）
- oh-my-moda-config `--lib`：1299 項通過（run 52970002104）
- oh-my-moda-agent `--lib`：1658 項通過（run 52968758280）
- oh-my-moda-cli `sa346_`：130 項通過（run 52969002662）
- oh-my-moda-cli `d124_`：16 項通過（run 52969374825）
- oh-my-moda-cli `d201_`：9 項通過（run 52969672874）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1105 5ac189e94306a62478aacb61b08819203ad8f634（pr_merge.py）
