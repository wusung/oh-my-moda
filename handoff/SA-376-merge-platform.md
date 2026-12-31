**Task ID:** SA-376
**PR:** #1092 https://github.com/wusung/oh-my-moda/pull/1092
**分支：** SA-376-swe-20262759
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262759
**Head：** 090be4c21a1c457fe4cf6896b7eaeb742dddb841
**標題：** 支援用戶端憑證（mTLS）與憑證輪替
**開立：** task_pr.py 2026-12-31 17:52:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-376
**分支:** SA-376-swe-20262759

## 改動（第 2 批）

- 支援用戶端憑證（mTLS）：`CLAUDE_CODE_CLIENT_CERT`、`CLAUDE_CODE_CLIENT_KEY` 指定 PEM 檔，加密的 PKCS#8 私鑰以 `CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 解密。適用於所有 HTTPS 連線（模型端點、MCP、HTTP hook）。
- 憑證輪替：模型請求因連線問題重試之前，重新讀取兩個檔，不必重新啟動。新檔不能用時沿用原憑證；`CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION=1` 可關閉。
- 設定不完整、檔案不能用或密碼錯誤時照常啟動，原因寫在 debug log，連線失敗時附在錯誤訊息。
- 密碼不傳給子程序，也不出現在輸出與 log。

兩個路徑變數都沒設時，TLS 設定與現在相同。

## 不含

`/status` 顯示代理與憑證（FR-327-13），等 `/status` 指令完成。

## 相依套件

新增 `pkcs8`（純 Rust，解密私鑰）；測試另用 `pkcs5`。測試憑證與私鑰都在執行時產生。

## 測試

Commit `090be4c21`：

- oh-my-moda-cli `sa376_`：32 項通過（run 52939918561）
- oh-my-moda-cli `d116_`：10 項通過（run 52940280599）
- oh-my-moda-cli `d145_`：68 項通過（run 52940596818）
- oh-my-moda-cli `d151_`：24 項通過（run 52940911765）
- oh-my-moda-cli `d245_`：17 項通過（run 52941214880）
- oh-my-moda-model `--lib`：210 項通過（run 52941636039）
- oh-my-moda-model `全部整合測試`：142 項通過（run 52941823127）
- oh-my-moda-config `--lib`：1272 項通過（run 52942503746）
- oh-my-moda-hooks `--lib`：214 項通過（run 52942869002）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1092 2475898623b85f734806480ec8d716f37cd619c6（pr_merge.py）
