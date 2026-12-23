**Task ID:** D-116
**PR:** #636 https://github.com/wusung/oh-my-moda/pull/636
**分支：** D-116-swe-20262242
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242
**Head：** c0a87f28f1fa3fd38ffcaca1d22397134a8b7dce
**標題：** D-116: 子程序不再繼承使用者的金鑰環境變數
**開立：** task_pr.py 2026-12-23 12:53:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
ommd 啟動的第三方子程序不再繼承使用者的金鑰環境變數。

原本只有 Bash 與 hook 會移除金鑰變數，且清單漏了 `MODA_API_KEY`；`statusLine`、stdio MCP、MCP 健康檢查與外掛安裝命令完全沒有移除，第三方命令因此會從環境變數拿到金鑰。

## 改動

- `SENSITIVE_ENV_VARS` 加入 `MODA_API_KEY`。
- 移除邏輯收成 `oh_my_moda_config::env::subprocess::remove_inherited_credentials`，上述六種子程序共用。
- stdio MCP 先移除繼承的金鑰，再套用伺服器設定的 `env`，明確給的值照常傳入。
- MCP 健康檢查一併套用伺服器的 `env`，避免靠 `env` 取得金鑰的伺服器被誤判為不可達。
- ommd 自己的背景子行程不變，仍保留金鑰。

**不在本 PR 範圍**：Bash 命令仍可由 `/proc/<ommd 的 PID>/environ` 讀到主程序的金鑰，由 D-187 處理；`docs/usage.md` 保留這項安全提醒。

## 行為變更

依賴繼承金鑰的下列命令會拿不到金鑰：

- **stdio MCP 伺服器**：在該伺服器的 `env` 明寫金鑰。值會原樣傳入，目前不展開 `${VAR}`；請放在 user 或 local scope，不要寫進會提交的 `.mcp.json`。
- **`statusLine` 命令與外掛安裝命令**：改從憑證檔或其他來源取得金鑰。
- **Bash 命令與 hook**：現在也不會繼承 `MODA_API_KEY`（其他金鑰變數原本就已移除）。

`PATH`、`HOME`、`HTTPS_PROXY` 與自訂變數照常傳入。

## 本次更新：併入 main，解 `docs/usage.md` 的衝突

- 衝突只有「Bash 工具與 hook 的子程序環境移除憑證變數」一節。main 的安全提醒（D-187）整段保留，說明句與清單採本 PR 的版本。
- 刪掉原說明句的「避免……讀到憑證」，D-187 修正前這個說法不成立。
- 已知限制標明只適用 v0.10.0 與更早的版本，v0.11.0 起修正、尚未出版。
- 逐一核對非測試碼的 `Command::new`，沒有漏掉的第三方命令；skill 腳本原本就以 `env_clear()` 加允許清單執行。
- 沒有改動產品碼。

## 測試

`d116_subprocess_env.rs` 以假金鑰與本機 stub 驗證六種子程序、MCP `env` 明確值，以及主行程仍用環境變數的金鑰送出模型請求。

本機在併入 main `a87107513` 後的結果：

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：2933 passed、0 failed、4 ignored；`d116_subprocess_env` 10 個全過。
- `module_lint.py`：通過。

之後 main 前進到 `201969237`，已確認沒有衝突，但這個組合沒有在本機跑測試，由 CI 判定。

## 任務資訊

- Task ID：D-116
- 分支：D-116-swe-20262242
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242

```
c0a87f28f D-116: 併入 main，解 usage.md 子程序環境一節的衝突
b26a2b0a4 D-116: 測試的預期清單補上 OMMD_TRUST_WORKSPACE（配合 D-113）
3b73a5f36 Merge branch 'main' into D-116-swe-20262242
0a48b2da2 D-116: 併入含 #649 的 main 後補本輪筆記
288aab265 Merge branch 'main' into D-116-swe-20262242
2b89c04ea D-116: 併入 main，解 hook.rs 的 use 區塊衝突
5c3858069 D-116: 子程序不再繼承使用者的金鑰環境變數
```

## 驗收條件

- 六種第三方子程序（Bash、hook、`statusLine`、stdio MCP、MCP 健康檢查、外掛安裝命令）的環境都不含清單內的金鑰變數，一般變數照常傳入。
- MCP 伺服器 `env` 明確給的金鑰仍會傳入。
- 主行程仍能用環境變數的金鑰送出模型請求。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #636 f0aa6d1b64c05de9fcc78407f87a44246f72eb25（pr_merge.py）
