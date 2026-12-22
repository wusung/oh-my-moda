**Task ID:** D-116
**PR:** #636 https://github.com/wusung/oh-my-moda/pull/636
**分支：** D-116-swe-20262242
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242
**Head：** 5c385806937c46c6b89d8ac91d916badf1209608
**標題：** D-116: 子程序不再繼承使用者的金鑰環境變數
**開立：** task_pr.py 2026-12-23 00:36:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
ommd 啟動的第三方子程序不再繼承使用者的金鑰環境變數。

原本只有 Bash 與 hook 會移除金鑰變數，且清單漏了 `MODA_API_KEY`；`statusLine`、stdio MCP、MCP 健康檢查與外掛安裝命令完全沒有移除，第三方命令因此讀得到金鑰。

## 改動

- `SENSITIVE_ENV_VARS` 加入 `MODA_API_KEY`。
- 移除邏輯收成 `oh_my_moda_config::env::subprocess::remove_inherited_credentials`，上述六種子程序共用。
- stdio MCP 先移除繼承的金鑰，再套用伺服器設定的 `env`，明確給的值照常傳入。
- MCP 健康檢查一併套用伺服器的 `env`，避免靠 `env` 取得金鑰的伺服器被誤判為不可達。
- ommd 自己的背景子行程不變，仍保留金鑰。

## 行為變更

依賴繼承金鑰的下列命令會拿不到金鑰：

- **stdio MCP 伺服器**：在該伺服器的 `env` 明寫金鑰。值會原樣傳入，目前不展開 `${VAR}`；請放在 user 或 local scope，不要寫進會提交的 `.mcp.json`。
- **`statusLine` 命令與外掛安裝命令**：改從憑證檔或其他來源取得金鑰。
- **Bash 命令與 hook**：現在也讀不到 `MODA_API_KEY`（其他金鑰變數原本就已移除）。

`PATH`、`HOME`、`HTTPS_PROXY` 與自訂變數照常傳入。

## 測試

- 新增 `d116_subprocess_env.rs`：以假金鑰與本機 stub 逐一驗證六種子程序、MCP `env` 明確值，以及主行程仍用環境變數的金鑰送出模型請求。修正前 9 個失敗，修正後 10 個全過。
- `cargo test --workspace --no-fail-fast`：2122 passed、0 failed、1 ignored。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
