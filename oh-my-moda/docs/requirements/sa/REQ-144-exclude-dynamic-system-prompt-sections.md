# 功能描述
`--exclude-dynamic-system-prompt-sections` 選項可將每位使用者／每台機器不同的動態段落（cwd、環境資訊、memory paths、git status、auto-memory 位置）從 system prompt 移出，併入第一則 user message，使相同任務在不同使用者／機器上的 system prompt 前綴一致，提升 prompt-cache 重用。僅在使用預設 system prompt 時適用（當使用 `--system-prompt` 或 `--system-prompt-file` 時被忽略）。

# Claude Code 行為（來源）
`claude --help`（v2.1.337，2026-12-05 讀取）逐字：
> `--exclude-dynamic-system-prompt-sections`
>     Move per-machine sections (cwd, env info, memory paths, git status) from the system prompt into the first user message. Improves cross-user prompt-cache reuse. Only applies with the default system prompt (ignored with --system-prompt). (default: false)

Claude Code CLI reference（https://code.claude.com/docs/en/cli-reference ，2026-12-05 讀取）逐字：
> | `--exclude-dynamic-system-prompt-sections` | Move per-user context, such as the auto memory location, out of the system prompt and into the first user message. Improves prompt-cache reuse across different users and machines running the same task. Only applies with the default system prompt; ignored when `--system-prompt` or `--system-prompt-file` is set. Use with `-p` for scripted, multi-user workloads | `claude -p --exclude-dynamic-system-prompt-sections "query"` >

補充脈絡（不改寫來源語意）：
- 來源只明示三件事：(1) 移出動態段落；(2) 放入第一則 user message；(3) 僅適用於預設 system prompt。
- 來源未說明：哪些段落被視為「動態段落」（cwd、env info、memory paths、git status、auto-memory 位置是否完整？）；移動後在 user message 中的具體格式；是否會影響現有的 user message 內容（如是否追加或取代）；此選項與 `--system-prompt-snapshot` 的互動（兩者是否可同時使用？開放問題）；在非互動（`-p`）模式下的行為是否與互動模式一致；是否會影響 `claude --print` 的輸出；此選項是否會被記錄在 session 中；預設值為 false 時的行為細節（是否真的不移動？）。這些列為開放問題，不自行發明。

# 使用者故事
作為以 `-p` 在多台機器／多位使用者上跑相同腳本的開發者，我希望 system prompt 的穩定前綴能跨機器一致，使 API 端的 prompt cache 命中率最大化，降低延遲與成本；同時希望在需要客製化 system prompt（如透過 `--system-prompt` 添加自訂文字）時，此選項不會干擾我的設定。

# 功能需求 (FR)
- FR-144-01：ommd 必須解析 `--exclude-dynamic-system-prompt-sections` 旗標；當此旗標被設定時，ommd 必須將 cwd、env info、memory paths、git status、auto-memory 位置等動態段落從 system prompt 中移除，並將其內容插入到第一則 user message 的開頭或結尾（具體位置依開放問題裁決）。
- FR-144-02：當未設定 `--exclude-dynamic-system-prompt-sections` 旗標（預設值 false）時，ommd 必須不修改 system prompt，動態段落保留在 system prompt 中。
- FR-144-03：當使用 `--system-prompt` 或 `--system-prompt-file` 時，ommd 必須忽略 `--exclude-dynamic-system-prompt-sections` 旗標，不執行任何移動動態段落的操作。
- FR-144-04：移動後的動態段落內容必須可在第一則 user message 中被觀測到（不得被靜默刪除或遺失）。
- FR-144-05：ommd 必須提供對應的設定鍵（例如 `excludeDynamicSystemPromptSections`）在 settings.json 中，允許使用者透過設定檔啟用此行為。

# 非功能需求
- NFR-144-01：移動動態段落不得改變其原始內容或結構；價值必須準確傳輸。
- NFR-144-02：此選項不得影響 system prompt 中的靜態段落（如預設系統提示、使用者透過 `--system-prompt` 添加的內容）。
- NFR-144-03：在 `--print` 模式下，此選項必須仍能正常運作，且移動後的動態段落必須可在輸出的第一則 user message 中看到。
- NFR-144-04：此選項不得導致 session transcript 中的訊息順序或內容發生異變（僅改變第一則 user message 的內容）。

# 驗收條件（可測試）
- AC-144-01：在未設定 `--exclude-dynamic-system-prompt-sections` 旗標下，執行 `ommd --print "hello"`；檢查 system prompt 是否包含 cwd 等動態資訊（可透過除錯模式或內部狀態驗證）。
- AC-144-02：在設定 `--exclude-dynamic-system-prompt-sections` 旗標下，執行 `ommd --print "hello"`；檢查第一則 user message 是否包含 cwd 等動態資訊，且 system prompt 中不得包含該資訊。
- AC-144-03：在設定 `--system-prompt "custom"` 和 `--exclude-dynamic-system-prompt-sections` 旗標下，執行 `ommd --print "hello"`；檢查 system prompt 是否為 "custom"，且第一則 user message 是否包含動態資訊（此時動態段落應該被移動，因為來源說僅在預設 system prompt 時適用？實際來源說："Only applies with the default system prompt (ignored with --system-prompt)"，因此在這種情況下應不移動。待開放問題裁決）。
- AC-144-04：透過 settings.json 設定 `"excludeDynamicSystemPromptSections": true`，啟動 ommd 後執行簡單請求，檢查行為是否與命令列旗標一致。

# 開放問題（待確認，不自行決定）
- 動態段落的具體清單：是否僅限 cwd、env info、memory paths、git status，或還包括 auto-memory 位置、其他內建變數？
- 移動後的動態段落在 user message 中的具體格式（是否以特定標記包裝？是否為純文字？）
- 此選項與 `--system-prompt-snapshot` 的互動：兩者是否可同時使用？若同時使用，移動後的動態段落是否會被包含在 snapshot 中？
- 在非互動（`-p`）模式下，此選項的行為是否與互動模式一致？是否仍會移動動態段落？
- 此選項是否會被記錄在 session 中（例如在 `claude --resume` 時）？
- 預設值為 false 時的行為細節：是否真的不移動動態段落？是否有任何副作用？
- 移動動態段落後，是否會影響現有的 user message 內容（如是否追加或取代原始 user message）？

# 相依
- REQ-010-session-resume.md（會話識別與 resume 行為）
- REQ-022-config.md（settings.json 結構）
- REQ-155-system-prompt-snapshot.md（system prompt 快照功能，兩者可能互斥或需併用）

# 建議里程碑
M2 — 範圍聚焦於單一旗標的解析與行為，依賴現有會話與設定系統；實際排程由 PM 依 backlog 決定。

# 變更紀錄
- 2026-12-06：初始版本，根據 `claude --help` 與 CLI reference 撰寫。