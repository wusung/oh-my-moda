# 功能描述
`/permissions` 介面新增「拒絕無效規則」行為：當使用者新增一條在下次啟動時會被略過（永不生效）的權限規則時，`/permissions` 必須拒絕該規則並說明原因，而不是靜默接受一條永遠不會觸發的規則。典型例子：只有 `rm -rf`、缺少工具名稱的規則。

# Claude Code 行為（含來源）
- Claude Code 2.1.332（2026-11-25）changelog（improvements 節），原文：
  - "Improved `/permissions` to refuse a rule that would be skipped at the next start, such as `rm -rf` with no tool name, and to show the reason"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- 既有權限模式見 REQ-002-permission-mode；預設模式與 `--dangerously-skip-permissions` 見 REQ-019-allow-dangerously-skip-permissions；權限規則的完整語法（`Tool(pattern)`）與 Bash 複合指令匹配限制見官方 permissions 文件。

# 使用者故事
作為維護團隊權限政策的管理員，我希望 `/permissions` 直接拒絕無法生效的規則並說明原因，避免「以為已設 deny 規則、實際上該規則從不匹配」的假安全感。

# 功能需求 (FR)
- FR-116-01：`/permissions` 新增或編輯規則時，系統必須先驗證該規則在下次啟動時是否會被略過（例如缺少工具名稱、語法無法解析、工具不存在、pattern 永遠不匹配）；若會，必須拒絕並顯示原因。
- FR-116-02：拒絕原因必須可操作（指出問題位置與修正方向），例如「規則缺少工具名稱；請改為 `Bash(rm -rf *)` 之類含工具前綴的形式」。
- FR-116-03：驗證範圍至少涵蓋：缺失工具名、未知工具名、空 pattern、無法解析的語法。是否涵蓋「工具存在但 pattern 永不成立」（如不可能的正則）由實作決定，但必須記錄於文件。
- FR-116-04：拒絕的規則不得寫入任何 settings 層（managed/user/project）；既有已寫入的無效規則不得被靜默刪除，但啟動與 `/permissions` 顯示時必須標示其「將被略過」。
- FR-116-05：驗證錯誤不得影響其他有效規則的載入；一個無效規則不得導致整個 permissions 區段失效。
- FR-116-06：非互動（`-p`）模式下若 settings 含此類規則，啟動時必須在 stderr 或 debug log 記錄警告，指出規則與原因（供 CI 稽核）。

# 非功能需求
- NFR-116-01：驗證在 `/permissions` 開啟時即時完成（< 200 ms，不需網路）。
- NFR-116-02：錯誤訊息不得洩漏 settings 檔案中不相關的秘密值（僅印出該規則本身）。
- NFR-116-03：managed settings 中的無效規則同樣被標示，且錯誤訊息註明來源檔案，不阻止啟動。

# 驗收條件（可測試）
- AC-116-01：在 `/permissions` 嘗試加入 `rm -rf`（無工具名前綴），被拒絕且顯示原因；settings 檔案中不出現該規則。
- AC-116-02：加入 `Bash(rm -rf *)`（合法）成功；`/permissions` 清單可見。
- AC-116-03：settings 中手動植入一條無效規則後啟動：CLI 正常啟動，stderr/debug log 含警告並指出該規則與原因；其他規則照常生效。
- AC-116-04：managed settings 中植入無效規則 → 啟動不中斷，`/permissions` 標示來源為 managed 且顯示將被略過。
- AC-116-05：無效規則不影響 `deny`/`ask`/`allow` 其他條目的載入順序與語義。

# 相依
- REQ-002-permission-mode（權限模式）
- REQ-019-allow-dangerously-skip-permissions（bypass 旗標邊界）
- REQ-011-config-layers（settings 層級與優先序）
- 官方 permissions 文件（規則語法 `Tool(pattern)`、Bash 規則限制）

# 建議里程碑
M2 — 權限政策面小型強化；可隨 permissions 系統一併釋出。

# 開放問題
- changelog 未列舉全部會被「下次啟動略過」的規則類型；需對照實作或官方文件枚舉（例如僅格式錯誤、或也含未知工具）。
- 拒絕後是否提供「自動修正建議」（如自動補 `Bash(...)`）未述明；本 REQ 僅要求顯示原因。
- managed settings 無法被終端使用者修改，其無效規則的呈現管道（log vs 啟動警告）需實測確認。
