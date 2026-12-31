**Task ID:** SA-366
**PR:** #1097 https://github.com/wusung/oh-my-moda/pull/1097
**分支：** SA-366-swe-20262771
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771
**Head：** 8678ee51577314ef54735a16b4c28aca03a432e3
**標題：** 互動模式 /login、/logout 支援 ChatGPT 帳號
**開立：** task_pr.py 2027-01-01 01:07:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-366
**分支:** SA-366-swe-20262771

可以用 ChatGPT 帳號登入、切換、查看與登出（REQ-324 第 1、2 張）。還不能用 ChatGPT 訂閱執行模型，那是第 3 張。

這張已包含 #1087 的全部內容，合入這張就不需要另外合入 #1087。

## 改動

登入程式庫（`oh-my-moda-agent/src/auth/chatgpt/`）：

- 產生授權網址（state、nonce、PKCE），只在 127.0.0.1 等瀏覽器導回，並以 OpenAI 公開的 JWKS 驗證 ID token。
- token 剩 300 秒以內時更新；以檔案鎖確保同時只有一個程序更新。
- 登出時撤銷 token 並清除本機資料；伺服器沒有確認時會回報。
- 帳號存在 `~/.ommd/chatgpt/accounts.json`，不放進 `.credentials.json`，因為舊版 ommd 改寫後者時會丟掉不認得的欄位。

指令：

- `ommd auth login --provider chatgpt`：印出授權網址並開啟瀏覽器，期限 5 分鐘。SSH 連線或沒有圖形環境時改印 `ssh -L` 的做法；stdin 是終端時，也可以貼上瀏覽器最後停留的網址，輸入不回顯。
- 已有帳號時先列選單；選還在登入狀態的其他帳號會直接切換。
- `ommd auth status` 列出 ChatGPT 帳號（JSON 欄位 `chatgptAccounts`）；沒有帳號時輸出不變。
- `ommd auth logout` 一併登出 ChatGPT 帳號；`--provider chatgpt` 只登出 ChatGPT。

會話內：

- `/login` 的清單第 2 項是 `Continue with ChatGPT`，也可以輸入 `/login chatgpt`。`moda` 仍是第 1 項與預設。
- 取消、逾時或失敗時只印訊息，會話繼續，帳號不變。
- `/logout chatgpt` 登出全部 ChatGPT 帳號；`/logout` 先清除憑證庫，再登出 ChatGPT，其中一項失敗時兩項的結果都會說明。

## 安全

- 端點是常數，沒有設定或環境變數可以改。
- token、授權碼與 verifier 不會出現在 `Debug` 或錯誤訊息。
- 沙盒預設隱藏 `~/.ommd/chatgpt/` 整個目錄，包含更新時的暫存檔。寫入被中斷而殘留的暫存檔，會在下次儲存時清除。
- `oh-my-moda-agent` 新增直接相依 `ring`、`base64`、`url`；三者原本就在相依樹內。

## 測試

Commit `8678ee515`：

- oh-my-moda-cli `sa340_`：31 項通過（run 53002948628）
- oh-my-moda-cli `sa366_`：18 項通過（run 53003422658）
- oh-my-moda-cli `d258_`：20 項通過（run 53003769333）
- oh-my-moda-cli `sa064_`：5 項通過（run 53004127234）
- oh-my-moda-cli `d242_`：36 項通過（run 53004486081）
- oh-my-moda-agent `--lib`：1807 項通過（run 53004920104）

執行檔的測試不走到換取或撤銷 token；這兩步由程式庫測試以本機假伺服器涵蓋。測試只用假 token，沒有連線到 OpenAI。以真實帳號登入尚未驗證，Windows 上的貼上輸入也尚未實測。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** ChatGPT token 檔未列入沙盒隱藏清單，補上並重新審查後才可合併（lead 2026-12-31）
