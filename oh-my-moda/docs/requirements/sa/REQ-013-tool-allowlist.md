# 功能描述
工具允許清單功能允許用戶透過 --allowed-tools 和 --disallowed-tools 選項指定 Claude Code 可以使用的工具，提供精確的工具存取控制和安全限制。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--allowed-tools <tools...>`: 逗號或空格分隔的工具名稱列表來允許（例如： "Bash(git *) Edit"）
- `--disallowed-tools <tools...>`: 逗號或空格分隔的工具名稱列表來拒絕（例如： "Bash(git *) Edit"）【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個關心安全和資源控制的開發者或系統管理員，我想要能夠精確指定 Claude Code 可以使用哪些內建工具，這樣我就可以限制不必要的系統存取或防止特定類型的操作。此外，我想要能夠在不同的工作環境中快速切換工具限制，以適應不同的安全政策和工作需求。這將使我在開放原始碼貢獻、供應鏈安全或受管環境中能夠更有信心地使用 Claude Code。

# 功能需求 (FR)
FR-013-01: 系統必須接受 `--allowed-tools <tools...>` 選項來指定允許的工具清單
FR-013-02: 系統必須接受 `--disallowed-tools <tools...>` 選項來指定被拒絕的工具清單
FR-013-03: 當同時指定 --allowed-tools 和 --disallowed-tools 時，系統必須先套用允許清單，然後從中移除被拒絕的工具；deny 優先，被 --disallowed-tools 命中的呼叫一律拒絕，即使同時符合更具體的 allow 規則（PM 2026-12-20 補述，對標 CC）
FR-013-04: 系統必須支援工具名稱的通配符匹配（例如： "Bash(git *)" 來匹配所有以 "git" 開頭的 Bash 工具變體）
FR-013-05: 系統必須提供方式來查看當前配置的允許和被拒絕工具清單。方式為互動模式的 `/permissions`；`-p "/permissions"` 照 CC 不可用，依 REQ-296 FR-296-03（PM 2026-12-22 裁決 OQ-1）
FR-013-06: 系統必須適當處理無效的工具名稱（應該提供警告但繼續使用預設行為）

# 非功能需求
NFR-013-01: 工具允許清單的處理不應該顯著增加啟動時間
NFR-013-02: 系統應該提供清晰的文檔說明支援的工具名稱格式和通配符規則
NFR-013-03: 系統應該適當處理工具名稱的大小寫敏感性
NFR-013-04: 工具允許清單應該與內建工具選擇機制（--tools）正常互動

# 驗收條件（可測試）
AC-013-01: 執行 `claude --allowed-tools "Bash,Edit" --print "test"` 時，系統應該只允許 Bash 和 Edit 工具
AC-013-02: 執行 `claude --disallowed-tools "Bash" --print "test"` 時，系統應該禁止 Bash 工具但允許其他所有工具
AC-013-03: 執行 `claude --allowed-tools "Bash(git *)" --disallowed-tools "Bash" --print "test"` 時，deny 優先：`--disallowed-tools "Bash"` 擋掉所有 Bash 呼叫，`git status` 等以 "git" 開頭的指令也被拒（與 Claude Code 一致：deny 規則優先於 allow，不論 allow 規則多具體）
  - PM 修訂 2026-12-20：原文「應該只允許以 "git" 開頭的 Bash 工具變體」與 Claude Code 衝突（CC 權限規則評估順序 deny → ask → allow，deny 命中即拒），依產品原則對標 CC 改寫。來源：lead 提報（SA-013 Redo PR #470，409c3248d）。
AC-013-04: 執行 `claude --allowed-tools "InvalidTool" --print "test"` 時，系統應該提供適當的警告但繼續運行
AC-013-05: 互動模式執行 `/permissions`，顯示當前配置的允許和被拒絕工具清單；`-p "/permissions"` 印 `/permissions isn't available in this environment.`，不送模型，結束碼 0（後半於 SA-318 驗收）

# 相依
- 內建工具管理系統（必須能夠識別和分類 Claude Code 的內建工具）
- 工具存取控制系統（必須能夠根據 --allowed-tools 和 --disallowed-tools 設定允許或拒絕工具存取）
- 字串解析系統（必須能夠解析工具清單和特殊值如通配符）
- 安全檢查系統（必須能夠在工具執行前檢查工具是否在允許清單中）
- 警告系統（必須能夠在檢測到問題時提供適當的使用者警告）

# 建議里程碑
M1 - 這是一個基礎的工具存取控制功能，應該在實作的最初階段就完成

# 開放問題
- 除了明確指定工具外，是否應該支援工具通配符或類別匹配的更進階功能？
- 預設工具集合應該包含哪些具體工具？
- 是否應該提供選項來指定工具的載入順序或優先級？
- 系統應該如何處理工具名稱的大小寫敏感性？
- 是否應該提供方式來將工具允許清單設定保存到配置檔案中？