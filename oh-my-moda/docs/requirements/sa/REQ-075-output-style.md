# 功能說明
Output style（輸出風格）是一組套用於整個會話的指令，改變 Claude 的角色、語氣與回應格式，而不改變權限或工具。內建風格（Proactive、Concise、Explanatory、Learning）可加上使用者自訂的 Markdown 風格檔；以 `/output-style` 指令、`/config` 選單或設定檔 `outputStyle` 欄位切換。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/output-styles（2026-12 擷取）：
- Output style 是「每次回應都遵循的指令」，不保證特定行為必然發生；需要強制保證的事項（如每次編輯後跑格式化）應改用 hook。{: .doc}
- 內建風格（Default 之外四種）：**Proactive**（主動開工、自行決定日常決策，但刪除資料或變更共用/生產系統前仍會先確認；不改變權限模式）、**Concise**（先講結果、去除開場白與敘述，單一問題 1-3 句；被明確要求或涉及安全/錯誤資訊時仍完整輸出）、**Explanatory**（附 `Insight` 區塊說明選擇理由）、**Learning**（附 Insight 且留 `TODO(human)` 讓使用者寫部分程式）。{: .doc}
- 切換方式：`/output-style <style>`（無參數時列出並標示目前項）；`/config` 選單選擇；設定檔 `outputStyle` 欄位；選擇寫入 `.claude/settings.local.json`（local project level）。設定值大小寫敏感，拼錯會退回 Default；`/output-style` 指令不分大小寫。{: .doc}
- 作用範圍：切換自下一則訊息起生效；對主對話與 fork 生效；**不影響 subagents**（subagent 使用自己的系統提示）。{: .doc}
- 自訂風格為 Markdown 檔（frontmatter + 指令），存放位置：`~/.claude/output-styles/`（使用者）、專案內 `.claude/output-styles/`（含巢狀，以最接近工作目錄者為準）、managed policy 目錄、或 plugin 的 `output-styles/`。{: .doc}
- Frontmatter 欄位（全選填）：`name`、`description`、`keep-coding-instructions`（`true` 時保留內建軟體工程指令，預設 false）、`force-for-plugin`（plugin 專用，強制套用）。欄位拼錯會被忽略且不報錯；YAML 解析失敗時以檔名載入、欄位全空。{: .doc}
- 終端機模式下啟動時讀取風格檔，工作階段中新增/修改風格檔需重啟生效。{: .doc}
- 非互動模式／Agent SDK／Remote Control 亦可切換；非互動與遠端僅能列出與選擇**內建風格**（需 v2.1.269+）。{: .doc}
- 自訂風格在 full system prompt 下預設移除內建 SWE 指令區段；要保留需設 `keep-coding-instructions: true`，且需 `CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT=0` 選擇 full prompt。{: .doc}

# 使用者故事
作為開發者，我希望用一個命令切換 Claude 在本會話的回應風格（精簡／附說明／教學式／主動式），並能撰寫自訂風格檔讓團隊共用統一的輸出規範，而不必每次在提示中重複說明。

# 功能需求 (FR)
- FR-075-01：系統必須內建 Proactive、Concise、Explanatory、Learning 四種風格，以及 `Default`（無額外指令）。
- FR-075-02：系統必須實作 `/output-style [style]`：無參數時列出可用風格並標示目前項；有參數時切換，參數不分大小寫；選擇寫入 `.claude/settings.local.json` 的 `outputStyle`。
- FR-075-03：系統必須支援自訂風格：從 `~/.claude/output-styles/`、專案 `.claude/output-styles/`（巢狀取最近者）、managed policy 目錄、plugin `output-styles/` 載入 `*.md`；檔名或 frontmatter `name` 決定風格名。
- FR-075-04：frontmatter 必須支援 `name`、`description`、`keep-coding-instructions`、`force-for-plugin`；未知欄位靜默忽略；YAML 解析失敗時以檔名載入且不中斷會話。
- FR-075-05：設定檔 `outputStyle` 值不符任何已載入風格名時，退回 Default（不得報錯中斷）；`/config` 選單與 `/output-style` 指令路徑必須與設定檔路徑行為一致。
- FR-075-06：套用範圍限主對話與 fork；subagent 不受影響；自下一則訊息起生效。
- FR-075-07：非互動模式／Agent SDK 必須支援列出與選擇內建風格；不支援的自訂風格選擇時須明確報錯。

# 非功能需求 (NFR)
- NFR-075-01：切換風格不得變更權限模式（Proactive ≠ auto permission mode），權限提示行為不變。
- NFR-075-02：風格檔讀取失敗（無權限、編碼錯誤）不得使會話無法啟動；記錄警告並退回 Default。
- NFR-075-03：風格解析應在會話開始時完成一次；熱切換時僅重讀當前風格檔。

# 驗收條件（可測試）
- AC-075-01：互動輸入 `/output-style concise` 後，下一則請求送出的 system prompt 含 Concise 風格指令，且 `outputStyle` 已寫入 `.claude/settings.local.json`；該指令本身不送給模型。模型回應的句數與有無前言只記錄，不作為判定條件。
- AC-075-02：設定 `outputStyle: "explanatory"`（小寫拼錯）時會話行為等同 Default；`/output-style Explanatory`（指令路徑）則正確切換。
- AC-075-03：建立 `.claude/output-styles/terse.md`（`name: Terse`），重啟後 `/output-style` 列表出現 Terse；選擇後送出的 system prompt 含檔內指令。子目錄巢狀放置時以最接近工作目錄者為準。
- AC-075-04：frontmatter 含未知欄位（如 `nmae: x`）時風格仍以檔名載入；YAML 語法錯誤時同樣能載入且不影響其他風格。
- AC-075-05：切換到 Explanatory 後，工具呼叫的權限提示行為與切換前一致。
- AC-075-06：`keep-coding-instructions: false`（預設）的自訂風格下，送出的 system prompt 不含內建 SWE 指令區段；設為 `true` 時保留。

# 相依
- REQ-011-config-layers（settings 層級與 `.claude/settings.local.json` 寫入）。
- REQ-003-slash-commands（`/output-style` 作為內建 slash command）。
- REQ-022-betas / context management（prompt caching 對切換成本的影響，非硬相依）。
- 與 plugin 系統（plugin 可附帶 output-styles，見 REQ-063-plugin-command）。

# 建議里程碑
M2 — 提升回應品質與可控性，工作量集中在設定解析與 UI 切換；可與 doctor（REQ-065）同批出。

# 開放問題
- ommd 是否支援 `CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT=0` 這類「full prompt」開關，或直接永遠使用完整提示？
- 風格在遠端控制（Remote Control）情境下的可用範圍？
- `outputStyle` 專案層級與使用者層級的覆寫順序文件需對齊 REQ-011。
