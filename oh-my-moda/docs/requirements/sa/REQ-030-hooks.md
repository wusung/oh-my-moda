# 功能說明
`--system-prompt <prompt>`、`--append-system-prompt <text>` 允許使用者在會話開始時自訂系統提示詞或附加附加文字。（原文中的 `--system-prompt-snapshot <id>` 已於 2026-12-05 勘誤，見下方「勘誤記錄」與 REQ-155-system-prompt-snapshot.md。）

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--system-prompt <prompt>`：在會話啟動時設定完整系統提示文字。{: .claude-help}
- `--append-system-prompt <text>`：在既有系統提示後附加額外文字。{: .claude-help}
- ~~`--system-prompt-snapshot <id>`：載入先前儲存的系統提示快照。{: .claude-help}~~ **SUPERSEDED（2026-12-05）**：實際語意為 `--system-prompt-snapshot <on|off>`——`on`（預設，`--bare` 外）：會話首次請求時建構並記錄 system prompt，之後每次請求與 resume 沿用記錄，直到 compact；`off`：每次請求重建。見 REQ-155 §來源（cli-reference 逐字引用）與 FR-155-01～05。

# 使用者故事
作為開發者，我希望能在會話開始時自訂系統提示，以便針對不同應用情境提供適當的上下文指示。（原文「或載入已儲存的提示快照」一句隨 `--system-prompt-snapshot` 勘誤一併作廢，見勘誤記錄。）

# 功能需求 (FR)
- FR-030-01：系統必須接受 `--system-prompt <prompt>`，在會話開始時設定完整系統提示。
- FR-030-02：系統必須接受 `--append-system-prompt <text>`，將文字附加於既有提示之後。
- FR-030-03：~~系統必須接受 `--system-prompt-snapshot <id>`，從快照庫載入指定 ID 的提示內容。~~ **SUPERSEDED by REQ-155（REQ-155-system-prompt-snapshot.md，FR-155-01～05）**。
- FR-030-04：~~當多個參數同時提供時，優先順序為 `--system-prompt` > `--append-system-prompt` > `--system-prompt-snapshot`。~~ **SUPERSEDED（2026-12-05 勘誤）**：`--system-prompt-snapshot` 不參與任何優先序（它不是文字來源，而是「記錄/重建」開關）。優先序語意：`--system-prompt-file`／`--system-prompt` 取代整個預設提示；`--append-system-prompt`／`--append-system-prompt-file` 附加其後；`--exclude-dynamic-system-prompt-sections` 僅在未設定 `--system-prompt`／`--system-prompt-file` 時生效。見 REQ-155。

# 非功能需求 (NFR)
- NFR-030-01：系統提示詞處理時間不可超過整體啟動時間的 5%。
- NFR-030-02：~~快照載入錯誤時必須回報清楚錯誤資訊（如快照不存在）。~~ **SUPERSEDED（2026-12-05 勘誤）**：快照模型（`<id>` 快照庫）不存在；快照持久化見 REQ-155 NFR-155-02/03（大小上限、不外洩）。

# 驗收條件（可測試）
- AC-030-01：執行 `ommd --system-prompt "You are a helpful assistant." --print "test"` 時，系統應在 REPL 前顯示設定的系統提示且不產生錯誤。
- AC-030-02：執行 `ommd --append-system-prompt "Please be concise." --print "test"` 時，系統應在原有提示後加上附加文字。
- AC-030-03：~~執行 `ommd --system-prompt-snapshot snap123 --print "test"` 時，若快照 `snap123` 不存在，系統須輸出 `Error: system prompt snapshot "snap123" not found.` 並退出。~~ **SUPERSEDED（2026-12-05 勘誤）**：`snap123` 形式不存在；快照驗收見 REQ-155 AC-155-01～05。

---

# 勘誤記錄（2026-12-05，PM 裁決，handoff/SA-155-pm-ruling.md，OQ-2）

1. `--system-prompt-snapshot` 原描述（`<id>` 載入先前快照、`--system-prompt` > `--append-system-prompt` > `--system-prompt-snapshot` 優先序）與 CC 實際語意不符。正確語意（cli-reference，2026-12-05 讀取）：`on`（預設，`--bare` 外）＝首次請求記錄、resume 沿用、compact 後重建；`off`＝每次請求重建；bare 預設 `off`；v2.1.257+ 可用。
2. FR-030-03、FR-030-04、AC-030-03、NFR-030-02 作廢（NFR-030-02 隨快照模型一併作廢，此項為勘誤範圍擴充，PM 裁決涵蓋「原地修訂」精神範圍）。
3. FR-030-01、FR-030-02、NFR-030-01、AC-030-01、AC-030-02 維持不變。
4. 替代規格見 `REQ-155-system-prompt-snapshot.md`（SA-155，M3，backlog 已登錄）。
5. 本勘誤不改變本檔 git 歷史；原始版本可於 git log 查閱。
