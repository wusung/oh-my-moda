**Task ID:** SA-366
**PR:** #1087 https://github.com/wusung/oh-my-moda/pull/1087
**分支：** SA-366-swe-20262757
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757
**Head：** 4ff149399cd4f3bbadf146ee3a9e5065b881ce14
**標題：** ChatGPT 登入的協定與憑證保存（第 1 張，尚無使用者入口）
**開立：** task_pr.py 2026-12-31 16:33:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-366
**分支:** SA-366-swe-20262757

SA-366 第 1 張：ChatGPT 登入的協定與憑證保存。只有程式庫與測試，使用者還看不到任何變化；第 2 張才加登入指令。

## 改動

都在 `oh-my-moda-agent/src/auth/chatgpt/`：

- 產生授權網址（state、nonce、PKCE），並檢查瀏覽器導回的結果。只監聽 127.0.0.1。
- 換取 token，並以 OpenAI 公開的 JWKS 驗證 ID token 的簽章、發行者、受眾、期限與 nonce。
- token 剩 300 秒以內時更新。refresh token 每次更新都會換新，因此以檔案鎖確保同時只有一個程序更新，且呼叫端被取消時仍會存檔。
- 登出時撤銷 token 並清除本機資料；伺服器沒有確認時會回報。
- 帳號存在 `~/.ommd/.chatgpt.json`，不放進 `.credentials.json`，因為舊版 ommd 改寫後者時會丟掉不認得的欄位。

端點是常數，沒有設定或環境變數可以改。token、授權碼與 verifier 不會出現在 `Debug` 或錯誤訊息。

## 相依套件

`oh-my-moda-agent` 直接使用 `ring`、`base64`、`url`。三者原本就在相依樹內。

## 測試

Commit `4ff149399`：

- oh-my-moda-agent `--lib`：67 項通過（run 52931511879）
- oh-my-moda-agent `--lib`：1707 項通過（run 52931774617）

測試只用假 token 與本機假伺服器，沒有連線到 OpenAI。以真實帳號登入尚未驗證，要等第 2 張有登入指令之後。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
