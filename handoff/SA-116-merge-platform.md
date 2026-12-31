**Task ID:** SA-116
**PR:** #1100 https://github.com/wusung/oh-my-moda/pull/1100
**分支：** SA-116-swe-20262778
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-20262778
**Head：** de12e158d99799e5112cba60586f2550e6633e50
**標題：** 互動模式新增 /status
**開立：** task_pr.py 2026-12-31 20:47:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-116
**分支:** SA-116-swe-20262778

## 內容

互動模式新增 `/status`（REQ-097 第 1 段），顯示版本、會話、目錄、模型、供應商、帳號來源與連線狀態。先前會回 `Unknown command`。

- 連線檢查查詢目前模型的端點，最多等 5 秒，不送出對話請求。其他列先印出，畫面不會停住。
- 不顯示金鑰、標頭值，以及網址中的帳號、密碼與查詢字串。
- `-p "/status"` 的輸出不變：`/status isn't available in this environment.`
- `Endpoint::display_host` 改為公開，讓 `/status` 只顯示主機名稱。

既有測試把 `/status` 當「不存在的指令」使用，改用 `/stickers`，斷言不變。

## 還沒做

- 回應進行中立即執行（FR-097-03）；目前會排隊。
- 背景會話的 `Session kind`（FR-097-02）。

## 測試

Commit `de12e158d`：

- oh-my-moda-cli `sa116_`：6 項通過（run 52965506551）
- oh-my-moda-cli `d198_`：26 項通過（run 52965852795）
- oh-my-moda-cli `d185_`：2 項通過（run 52966143096）
- oh-my-moda-cli `sa318_`：38 項通過（run 52966356436）
- oh-my-moda-agent `--lib`：1656 項通過（run 52966626208）
- oh-my-moda-config `--lib`：1299 項通過（run 52966943365）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1100 29437d16fd7cf3e644ad6301fec78c4007ad7a5c（pr_merge.py）
