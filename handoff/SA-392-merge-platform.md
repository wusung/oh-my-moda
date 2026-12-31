**Task ID:** SA-392
**PR:** #1076 https://github.com/wusung/oh-my-moda/pull/1076
**分支：** SA-392-swe-20262746
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-392-swe-20262746
**Head：** 65b777913748d3aace2e41e1cc7e702a002b61cd
**標題：** 代理定義的 hooks 會在該代理執行時生效
**開立：** task_pr.py 2026-12-31 14:00:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
代理定義（`.claude/agents/*.md` 與 `--agents`）的 `hooks` 現在會執行，先前會忽略並警告。hook 只在該代理執行時生效，寫法與設定檔的 `hooks` 相同。

依據：REQ-332 第 1 批。`Stop` 不在本 PR（SA-394），設定時只警告。

## 行為

- 只對該代理自己的工具呼叫生效，不影響主會話、其他代理與它再委派的代理。以 `--agent` 作為主會話時也會執行。
- 執行順序是設定檔、代理、外掛，任一個擋下就擋下。
- 作為子代理執行時，`PreToolUse` 的輸入新增 `agent_id` 與 `agent_type`。
- 專案層（含 `--add-dir`）的代理檔，只有資料夾本身受信任時才執行 hook；信任上層資料夾不算。沒有受信任時略過 hook 並警告一次，代理照常執行。
- `disableAllHooks`、managed 的 `allowManagedHooksOnly` 與 `--bare` 會停用代理的 hook。
- `hooks` 格式錯誤時，代理檔整個略過並列在 `ommd doctor`；`--agents` 直接報錯。

## 升級影響

已經寫在使用者層代理檔或 `--agents` 內的 `hooks`，升級後會開始執行。

## 測試

Commit `65b777913`：

- oh-my-moda-cli `sa392_`：12 項通過（run 52910936263）
- oh-my-moda-cli `sa381_`：28 項通過（run 52911195572）
- oh-my-moda-hooks `--lib`：210 項通過（run 52911454646）
- oh-my-moda-agent `--lib`：1564 項通過（run 52911633626）
- oh-my-moda-agent `subagent`：52 項通過（run 52911868571）
- oh-my-moda-cli `sa393_`：16 項通過（run 52912067254）
- oh-my-moda-cli `d196_`：49 項通過（run 52912278007）

`sa392_` 以 hook 收到的輸入判斷有沒有執行，每個「沒有執行」都有只差一個條件的對照。`sa381_` 有一項斷言改為新的行為：先前斷言警告「hooks（不會執行）」，現在斷言未受信任時略過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1076 a68058496f253ab794995986723586699e88c685（pr_merge.py）
