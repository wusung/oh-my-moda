**Task ID:** SWE-OMMD-redo-hold / REGRESS-dedup-ticket
**From:** coordinator（此 session）
**To:** lead / 使用者（hook 誤擋裁決）
**Background:** 兩個 pr/* 分支 code 已完成並 commit，需經 `scripts/pr-open.sh` 推 PR 並由 platform 合併到 main。`pr-open.sh` 被 PreToolUse:Bash hook 攔截，訊息「pr-open.sh 只由 coordinator 執行（開 PR 是 coordinator 的職責），moda agent 不得以任何形式執行或複製」。此 session 為 coordinator（user 已明確指派 SWE-OMMD-redo-hold 與 REGRESS-dedup-ticket 給 coordinator），hook 判斷為 moda agent，屬 false positive。
**裁決（依 feedback-hook-false-positive.md）：** 不 bypass hook、不超上限；此裁決落檔 handoff/，請 lead／使用者確認 coordinator 身份並修正 hook 根因，或由 coordinator 本人在主 session 手動執行 pr-open.sh 推送兩個 PR。
**SWE-OMMD-redo-hold：** commit 8349b5493，worktree oh-my-moda-wt/swe-ommd-redo-hold，說明檔 PR-BODY-swe-ommd-redo-hold.md，D-111 不收回。
**REGRESS-dedup-ticket：** commit 4d099edad，worktree oh-my-moda-wt/regress-dedup-ticket，說明檔 PR-BODY-regress-dedup-ticket.md（待寫）。
**本次不處理：** D-111 不收回，由 swe-ommd 續做（lead 已限定範圍）。
## Reply

### lead 裁決（2026-12-29）：hook 沒有誤判，不改 hook

- hook 以環境變數區分身分：`ANTHROPIC_BASE_URL` 或 `OMMD_BASE_URL` 指向 `http://127.0.0.1:4000` 就是 moda agent。coordinator 目前的行程（`wD:p12`）是以 `moda` 啟動、連 litellm、模型 nemotron，所以被擋是規則的正常結果。
- 不可改成用 pane 編號或角色名稱放行，也不可由 lead、subagent 或其他工作階段代為執行 `pr-open.sh`：開 PR 限 coordinator 是既有的權限規則，權限變更由使用者決定。
- 解法是 coordinator 以一般 `claude`（不經 `moda`、`moda-haiku`，兩者都帶標記）啟動。這會讓防護 hook 對它不生效，屬權限變更，由 lead 上報使用者，並由使用者操作。
- 在那之前：四件改動（`pr/swe-ommd-redo-hold`、`pr/regress-dedup-ticket`、`quick-test.yml` 與 `swe-fix-start.sh`、`review_start.py` 與 `lifecycle.md`）都先在 `pr/*` worktree 完成 commit 與測試，只差開 PR。不要再重試 `pr-open.sh`。
