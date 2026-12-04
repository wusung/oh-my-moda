# 功能說明
`--background` 參數允許使用者將 ommd CLI 以 daemon 背景模式啟動，將工作分離至後台程序，執行期間不會阻塞使用者輸入，可用於長時間任務或持續執行服務。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--background`：啟動 CLI 後新增一個已封裝的平行模式，將原子流程抽象為背景執行的子程序。{: .claude-help}

# 使用者故事
作為開發者，需要在執行長時間任務時避免阻塞介面，讓使用者可以繼續其他操作或立即取得回應。

# 功能需求 (FR)
- FR-036-01：系統必須接受 `--background` 參數，並在執行時切換為背景模式；啟動後輸出 `Background mode started`，並繼續執行原指令。
- FR-036-02：若未提供 `--background`，系統以一般互動模式執行。

# 非功能需求 (NFR)
- NFR-036-01：背景模式的資源開銷（CPU／記憶體）不得超過正常模式的 5%。
- NFR-036-02：背景模式的輸出訊息格式必須與非背景模式一致，且必須可由機器解析。

# 驗收條件（可測試）
- AC-036-01：執行 `ommd --background --print "test"` 時，系統應先輸出 `Background mode started`，並輸出 `test` 的執行結果，退出碼為 0。
- AC-036-02：執行 `ommd --print "test"`（無 `--background`）時，系統直接輸出 `test`，且不顯示 `Background mode started`，退出碼為 0。

# 相依
- 行程管理／daemon 化機制（例如 daemonize 或等效實作）
- 日誌系統（背景模式訊息需寫入 logs/ommd.log 或等價位置）

# 建議里程碑
M1 — 背景模式為核心執行模式之一，建議隨核心 CLI 一併實作

# 開放問題
- 背景模式的程序生命週期管理（啟動、監控、停止）應如何呈現給使用者？
- 背景模式的輸出應導向檔案、stdout，還是兩者皆可？
- 是否需要獨立的 `stop`／`status` 子命令管理背景程序？