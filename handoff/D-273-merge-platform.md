**Task ID:** D-273
**PR:** #991 https://github.com/wusung/oh-my-moda/pull/991
**分支：** D-273-swe-20262634
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-273-swe-20262634
**Head：** 9c1cdfbf4c2e2025068dcb9a779d793e230eb4e6
**標題：** 設定來源無法使用時報錯，不再略過其中的限制
**開立：** task_pr.py 2026-12-30 00:43:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`OMMD_SETTINGS_FILE` 指向不存在的檔案，或 `--config` 內含 `permissions` 時，ommd 仍照常執行，其中的 `deny` 規則不生效也沒有提示。

- `OMMD_SETTINGS_FILE`（含舊名）指向無法使用的檔案時，啟動會話會說明原因並以結束碼 1 結束。`mcp list` 等不啟動會話的命令不受影響；同時指定 `--settings` 時不檢查。
- `ommd respawn` 在停止舊行程之前先檢查，檔案無法使用時原本的行程繼續執行。
- `--config` 只採用 `model` 與 `max_tokens`；其他鍵在 stderr 提示一次，只列鍵名，不列值。
- `--config` 的 `max_tokens` 接受數字與字串；型別或值無效時報錯，結束碼 1。
- `OMMD_MANAGED_SETTINGS_FILE` 的相對路徑以啟動目錄解析，與 `--worktree` 併用時可以使用。
- `--settings <(命令)` 維持拒絕，訊息改為「not a regular file」。
- 使用說明已更新。

**行為變更：** shell 或 CI 設了 `OMMD_SETTINGS_FILE` 但檔案不存在時，以前會略過設定照常執行，現在無法啟動。請建立該檔（內容可以是 `{}`）或取消設定變數。`--config` 的 `model`、`max_tokens` 無效，或檔案頂層不是物件時，以前會略過，現在會報錯。

測試（GitHub Actions）：cli `d273_` 8、`d268_` 16、`sa013_` 9、`d145_` 68、`d114_` 63、`sa073_` 2、`d060_` 5、`sa217_` 10，全部通過。`setup/config_file/tests.rs` 的 2 項單元測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #991 03d4e8d6305003767b10da5f36089ead59a47383（pr_merge.py）
