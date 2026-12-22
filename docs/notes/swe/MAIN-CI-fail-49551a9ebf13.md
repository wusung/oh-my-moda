## 2026-12-21 swe-20262068

結果：verify-fail.md 列 sa043×7、sa074×1 失敗，屬 D-060 Redo 後的實作缺陷。
根因：D-060 將 resolve_max_tokens 改為 async，ommd 於發訊息前先打 GET /v1_models；sa043::mock() 與 sa074::start_mock() 未處理此請求，導致連線槽位位移（第一個腳本回覆被 GET 佔用）。
教訓：新增模擬 Messages API 時須同步處理 D-060 的 GET /v1_models 預檢（回 404 並 continue，不佔腳本回覆），參照 tests/common/mod.rs::start_echo_mock；勿假設所有連線都是 POST。

## 2026-12-21 swe-20262077

結果：verify-fail.md 退回項目「PR #537 與 main 衝突（head 041f7fa1d），GitHub 無法合併；沒有開著的 swe tab 負責此分支」，並列 sa043×7、sa074×1 失敗。
根因：main 已合入 PR #534（同一 D-060 GET /v1_models mock 修正，commit 09b458dca 開發），本分支基於較舊 main 重複修正 sa043/sa074 同一區塊，兩側改同一行造成合併衝突；非新缺陷。
教訓：開分支與重推前先 `git log main` 確認同類修正是否已合入，避免重複衝突；衝突以 `git merge main` 併入 main 取其中一版，不 rebase。
