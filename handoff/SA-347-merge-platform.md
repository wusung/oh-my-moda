**Task ID:** SA-347
**PR:** #1098 https://github.com/wusung/oh-my-moda/pull/1098
**分支：** SA-347-swe-20262770
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262770
**Head：** f9e6e03b23c8f0f49a9729d37fb9e09e7f53aafb
**標題：** 壓縮對話之前執行 PreCompact hook
**開立：** task_pr.py 2026-12-31 19:12:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-347
**分支:** SA-347-swe-20262770

## 改動

批次 6：支援 `PreCompact` hook（REQ-309 FR-309-20、REQ-310 FR-310-12）。手動 `/compact`、自動壓縮、請求太長後的重送與子代理的壓縮都會執行。

- `matcher` 比對 `manual`／`auto`。
- `decision: "block"`、exit 2，或失敗且設了 `onFailure: "block"` 時不壓縮。擋下手動壓縮不送請求；擋下自動壓縮照常送出完整對話，不計入反覆壓縮的判斷；擋下重送時回合以 `Prompt is too long` 結束。
- stdout 的純文字加入摘要的指示，每個 hook 最多 10,000 個字元。
- 同一回合相同的訊息只顯示一次；子代理只寫除錯紀錄。

`sa347_autocompact.rs` 只把共用工具改成 `pub(crate)`，測試內容不變。`d201_hook_events.rs` 的支援事件清單加上 `PreCompact`。

## 測試

Commit `f9e6e03b2`：

- oh-my-moda-cli `sa347_`：97 項通過（run 52948547590）
- oh-my-moda-cli `d201_`：9 項通過（run 52948908617）
- oh-my-moda-cli `sa346_`：115 項通過（run 52949178738）
- oh-my-moda-hooks `--lib`：224 項通過（run 52953289029）
- oh-my-moda-config `--lib`：1278 項通過（run 52953505219）
- oh-my-moda-agent `--lib`：1646 項通過（run 52953822147）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1098 e674c5740a37fcf75645b3bd862fc56c029ca8ae（pr_merge.py）
