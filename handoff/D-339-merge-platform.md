**Task ID:** D-339
**PR:** #1056 https://github.com/wusung/oh-my-moda/pull/1056
**分支：** D-339-swe-20262721
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-339-swe-20262721
**Head：** 0fd6c63d8852152a0547c16ffb1b888ecbfe3733
**標題：** /config 不印出金鑰、標頭值與網址中的密碼
**開立：** task_pr.py 2026-12-31 08:05:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-339：互動模式的 `/config` 不再印出金鑰、HTTP 標頭值與網址中的帳號密碼。

**原因**：`/config` 以 `Debug` 格式印出整份設定，`ModelSettings` 與 HTTP hook 直接 `derive(Debug)`，值會原樣顯示在畫面。

**做法**
- 修在型別本身，任何地方印出這些型別都不會帶出值：`model.api_key` 顯示 `<secret>`（沒有設定時為空字串）；HTTP hook 的標頭只列名稱；`model.endpoint`、HTTP hook 的 `url`、供應商的 `base_url` 去掉帳號、密碼、查詢字串與片段。
- hook 的警告每個會話只顯示一次，原本以 `Debug` 文字分辨不同的 hook。遮蔽後，網址相同、標頭值不同的兩個 hook 會被當成同一個，因此改為直接比對 `HookCommand`。

**照原樣顯示**：hook 與 `statusLine` 的 `command`、`args`、標頭名稱與 `allowedEnvVars`。`docs/usage.md` 已提醒金鑰不要直接寫在命令列。

**測試**（GitHub Actions `quick_test.py`，都在 `0c64ff678` 上執行；之後的 `55552efa1` 只補筆記中的 run 編號，再來只有併入 main）
- `oh-my-moda-config --lib`：1256 項通過，2 項略過（run 52865517127）
- `oh-my-moda-hooks --lib`：178 項通過（run 52865916161）
- `oh-my-moda-agent --lib`：1469 項通過（run 52866764421）
- `oh-my-moda-cli` `d339_`：1 項通過（run 52866125644）
- `oh-my-moda-cli` `d330_`：25 項通過（run 52866427100）

併入 main 之後只跑 `check` 與 module_lint，其餘測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1056 15831154e865380dbdfbe2e859234c178eab6595（pr_merge.py）
