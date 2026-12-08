**Task ID:** SA-016
**失敗項目：** 未能通過驗收條件 AC-016-04、AC-016-05、AC-016-06（debug-file 未建立日誌、未隱式啟用偵錯模式、無 debug-status 指令）
**真實輸出：**
見 `docs/test-reports/SA-016.md` 中的測試輸出：
- AC-016-04: 執行 `timeout 30 ./target/debug/ommd --debug-file /tmp/debug.log --print "test" </dev/null 2>&1 | head -10` 後，`ls -la /tmp/debug.log` 顯示「No such file or directory」。
- AC-016-05: 同上，無法確認偵錯模式被隱式啟用。
- AC-016-06: `timeout 30 ./target/debug/ommd --help 2>&1 | head -500 | grep -i status` 無輸出。
**建議修正點：** 
1. 確認 `--debug-file` 旗幟是否正確觸發日誌記錄功能，必要時檢查 logging 初始化是否在偵錯模式啟用時進行。
2. 確認 `--debug-file` 是否應該隱式設定 `--debug`（或等效），使偵錯模式啟用。
3. 新增一個指令（如 `ommd --debug-status`）來顯示目前偵錯模式狀態與過濾器設置，或在現有指令中提供此資訊。
**分類：** 實作缺陷
