**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** 076d09a88a274c794b3cfd4a78c4e63b1792f17d
**標題：** managed 設定損毀時不啟動
**開立：** task_pr.py 2027-01-01 09:12:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788

組織的 managed 設定損毀時，ommd 不再啟動；以前會照常執行，組織的限制可能因此失效。

- **不啟動（結束碼 1）：** managed 檔讀不到、不是合法 JSON、頂層不是物件，或 `deniedModels` 的型別無法解讀。`--safe-mode`、`--bare` 也一樣。錯誤只印路徑與鍵名或行列，不印檔案內容。`--version`、`--help`、`update`、`install`、`doctor` 仍可使用，`doctor` 會列出原因。
- **照常啟動並警告：** 限制類的鍵型別錯誤時取最嚴格的值。
- **行為變更：** managed 的 `availableModels` 為 `[]`、`null` 或只含保留字時，只能使用管理者設定的預設模型；以前視為沒有設定。
- **行為變更：** managed 檔在啟動時讀一次，修改後要重新啟動才生效。

既有測試 `d179_` 與三項 `req175_` 斷言的是舊行為，已改成新行為；使用者層與專案層設定檔損毀時的行為沒有改。

Commit `560690df1`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1339 項通過（run 53044925085）
- oh-my-moda-agent `--lib`：1735 項通過（run 53045337323）
- oh-my-moda-cli `--lib`：318 項通過（run 53045864317）
- oh-my-moda-cli `d414_`：6 項通過（run 53046523239）
- oh-my-moda-cli `d179_`：11 項通過（run 53047411329）
- oh-my-moda-cli `d174_`：24 項通過（run 53048052860）
- oh-my-moda-cli `sa359_`：43 項通過（run 53048768752）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
