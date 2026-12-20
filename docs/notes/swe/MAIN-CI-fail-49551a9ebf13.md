## 2026-12-21 swe-20262068

結果：verify-fail.md 列 sa043×7、sa074×1 失敗，屬 D-060 Redo 後的實作缺陷。
根因：D-060 將 resolve_max_tokens 改為 async，ommd 於發訊息前先打 GET /v1_models；sa043::mock() 與 sa074::start_mock() 未處理此請求，導致連線槽位位移（第一個腳本回覆被 GET 佔用）。
教訓：新增模擬 Messages API 時須同步處理 D-060 的 GET /v1_models 預檢（回 404 並 continue，不佔腳本回覆），參照 tests/common/mod.rs::start_echo_mock；勿假設所有連線都是 POST。
