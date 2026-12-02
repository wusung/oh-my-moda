# 功能說明
`--background` 參數允許使用者將 omd CLI 以 daemon 背景模式啟動，將工作分離至後台程序，執行期間不會阻塞使用者輸入，可用於長時間任務或持續執行服務。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--background`：啟動 CLI 後新增一個已封裝的平行模式，將原子流程抽象為背景執行的子程序。{: .claude-help}

# 使用者故事
作為開發者，需要在執行長時間任務時避免阻塞介面，讓使用者可以繼續其他操作或立即取得回應。

# 功能需求 (FR)
- FR-036-01：系統必須接受 `--background` 參數，並在執行時將模式改為背景模式，啟動後符名 "Background mode started" 並繼續執行原子命令。
- FR-036-02：若未提供 `--background`，系統一般不改变，以正常互動模式執行。

# 非功能需求 (NFR)
- NFR-036-01：背景模式執行的費用不能超過正常模式小也對5% 的度。
- NFR-036-02：背景模式後續訊息必須清晰，且輸出的符名與非背景模式後續符名完管一致。

# 驗收條件（可測試）
- AC-036-01：執行 `omd --background --print "test"` 時，系統應先輸出 "Background mode started" 並續行 `test` 並与不對話的執行结果相同。
- AC-036-02：執行 `omd --print "test"` （無 `--background`） 時，系絡應直接輸出 `test` 的結果，且不顯示 "Background mode started" 信息。