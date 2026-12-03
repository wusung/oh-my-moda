# 功能說明
`--background` 參數允許使用者將 omd CLI 以 daemon 背景模式啟動，將工作分離至後台程序，執行期間不阻塞使用者輸入，可用於長時間任務或持續服務。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--background`：啟動 CLI 後新增一個已封裝的平行模式，將原子流程抽象為背景執行的子程序。{: .claude-help}

# 使用者故事
作為開發者，我希望在執行需要長時間運算或持續監聽的指令時，能讓 CLI 於背景執行，避免阻塞終端，並能即時取得回應或在完成後取得結果。

# 功能需求 (FR)
- FR-036-01：系統必須接受 `--background` 參數，並在執行時切換為背景模式，啟動後立即輸出 "Background mode started"。
- FR-036-02：在背景模式下，原始指令的輸出仍須正確傳遞，且不會與使用者輸入互相干擾。
- FR-036-03：若未提供 `--background`，系統保持原有互動模式。

# 非功能需求 (NFR)
- NFR-036-01：背景模式的資源開銷不得超過正常模式的 5%。
- NFR-036-02：背景模式的錯誤訊息與正常模式保持一致，須以易於機器解析的格式呈現。
- NFR-036-03：背景模式啟動與關閉必須在 2 秒內完成。

# 驗收條件（可測試）
- AC-036-01：執行 `omd --background --print "test"` 時，系統應先輸出 `Background mode started`，然後正常輸出 `test` 的結果，且退出碼為 0。
- AC-036-02：執行 `omd --print "test"`（未加 `--background`）時，系統直接輸出 `test`，且不顯示 `Background mode started`。
- AC-036-03：在背景模式下執行失敗指令（如 `omd --background --invalid`），系統應回傳相同的錯誤訊息，且退出碼非 0。