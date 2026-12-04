# 功能描述
--remote-control-session-name-prefix <prefix> 選項允許用戶指定遠端控制會話名稱的前綴，用於自動生成會話名稱。

# Claude Code 行為（含來源）
當指定 `--remote-control-session-name-prefix <prefix>` 時，Claude Code 會使用給定的前綴來生成遠端控制會話的名稱。這個選項通常與 --remote-control 一起使用，以便更容易地識別和管理多個遠端控制會話。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個經常使用遠端控制功能且需要管理多個同時會話的開發者，我想要能夠指定會話名稱的前綴，這樣我就可以更容易地識別不同的遠端控制會話，特別是在自動化腳本或需要建立多個會話的情況下。

# 功能需求 (FR)
FR-048-01: 系統必須接受 `--remote-control-session-name-prefix` 選項後跟隨的前綴值
FR-048-02: 當同時指定 `--remote-control` 和 `--remote-control-session-name-prefix` 時，系統必須使用提供的前綴來生成會話名稱
FR-048-03: 生成的會話名稱必須以指定的前綴開頭

# 非功能需求
NFR-048-01: 此選項不應該增加啟動時間或執行時的顯著開銷
NFR-048-02: 功能應該與遠端控制功能正確互動
NFR-048-03: 無效的前綴值應該被適當地處理

# 驗收條件（可測試）
AC-048-01: 執行 `claude --remote-control --remote-control-session-name-prefix "mysession"` 時，生成的遠端控制會話名稱應該以 "mysession" 開頭
AC-048-02: 執行 `claude --remote-control-session-name-prefix "test-" --remote-control` 時，會話名稱應該類似 "test-<隨機字符或時間戳>" 的形式
AC-048-03: 未指定此選項時，系統應該使用預設的會話名稱生成方式

# 相依
- 遠端控制功能（此選項修飾遠端控制的行為）
- 會話命名系統（必須能夠根據前綴生成會話名稱）

# 建議里程碑
M2 - 這是一個遠端控制功能的增強特性，建議在遠端控制基本功能實作後添加

# 開放問題
- 會話名稱在前綴之後應該由什麼組成？隨機字符、時間戳還是其他？
- 是否應該允許使用這個選項而不同時指定 --remote-control？
- 前綴是否應該有長度或字符限制？