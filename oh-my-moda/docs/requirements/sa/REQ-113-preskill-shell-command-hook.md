# 功能描述
新增 `PreSkillShellCommand` hook 事件：在 skill 或 slash command 的「inline shell 指令」被載入／執行前觸發，hook 可拒絕該指令。此事件用於在技能執行前把關嵌在 skill 內文中的 shell 指令（如 `` !`npm test` `` 這類 inline shell），避免「安裝 skill 即等於授權其內嵌指令執行」。

# Claude Code 行為（含來源）
- Claude Code 2.1.332（2026-11-25）changelog：Added a `PreSkillShellCommand` hook event that can refuse a skill or command's inline shell commands as it loads; on 2.1.331 and older, a settings file naming it opens a dialog at start。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- 既有 hook 架構（command/prompt 型 hook、設定檔註冊、事件觸發、以結果阻擋或放行）見 REQ-004-hooks、REQ-109-interrupt-hook（Interrupt 事件為前例：新事件須有明確 payload 與阻擋語義）。
- 向後相容語義（changelog 明示）：2.1.331 以前的版本在啟動時若 settings 檔案列出此事件，會開啟一個 dialog（提示使用者此設定需要的版本／無法識別），而非靜默忽略或直接執行。

# 使用者故事
作為團隊管理者，我想在受管制的機器上安裝第三方 skill 時，不必逐一人工審核其內嵌的 shell 指令，而是用 hook 統一政策（例如禁止網路指令、禁止寫入家目錄以外路徑），並在 skill 載入當下即被拒絕執行，而不是等它跑起來才發現。

# 功能需求 (FR)
- FR-113-01：系統必須新增 `PreSkillShellCommand` hook 事件，於 skill／command 的 inline shell 指令被載入（執行前）時觸發；每條 inline shell 指令各觸發一次。
- FR-113-02：stdin JSON 照 CC（見「CC 2.1.358 實測」）：共同欄位外有 `tool_name:"Bash"`、`tool_input.command`、`tool_use_id`、`command_name`、`command_source`、`invoked_by`；子代理另有 `agent_id`、`agent_type`。沒有檔案路徑與行號欄位。
- FR-113-03：拒絕條件：exit 2、`permissionDecision` 為 `deny`／`ask`／`defer`、`decision:"block"`、回了 `updatedInput`、JSON 的 `hookEventName` 不是本事件、hook 型別為 `prompt`／`agent`。只跳過該指令，技能照常載入。`continue:false` 則停止整個回合。
- FR-113-04：`allow`、`decision:"approve"` 或無輸出 → 照原行為；hook 只能拒絕，**不能**取代權限核准。
- FR-113-05：照 CC（fail-open）：exit 1、逾時、純文字、壞 JSON、hook 程式不存在 → 指令**照常執行**；只有該 hook 設 `onFailure:"block"` 時拒絕。（原 fail-closed 預設與 CC 不符；若 PM 要保留，屬較嚴格的自訂。）
- FR-113-06：hook 決策必須寫入 debug log（事件、skill 名、指令、決策、耗時），以利稽核。
- FR-113-07：刪除（屬 CC 舊版行為，ommd 不適用）。
- FR-113-08：拒絕時指令位置代入 `[not run: blocked by hook: <理由>]`（無理由時 `[not run: blocked by hook]`）。

# 非功能需求
- NFR-113-01：hook 呼叫開銷不得顯著拖慢 skill 載入；每條 inline 指令的 hook 逾時預設應有上限（與其他 hook 一致），逾時依 FR-113-05 處理（預設指令照常執行，`onFailure:"block"` 才拒絕）並記錄。
- NFR-113-02：stdin 含共同欄位 `transcript_path`（照 CC）；不另附逐字稿內容。
- NFR-113-03：hook 執行必須沿用現有 hook 的沙盒與信任模型（workspace trust、managed settings 優先序）。
- NFR-113-04：事件名稱必須為穩定識別字 `PreSkillShellCommand`（大小寫一致），settings 中拼錯時啟動必須警告而非靜默忽略。

# 驗收條件（可測試）
- AC-113-01：一律拒絕的 hook（exit 2，stderr `R`）→ 指令不執行，內容為 `[not run: blocked by hook: R]`；stdin 含 `command_name`、`tool_input.command`、`command_source`。對照：hook 不輸出 → 執行。
- AC-113-02：註冊一個放行的 hook，同一 skill 的 inline shell 指令正常執行，行為與無 hook 時一致。
- AC-113-03：hook 以 exit code 2（或設定檔約定的 blocking 路徑）拒絕時，skill 載入不中斷整體 CLI；錯誤訊息包含觸發的指令與 hook 名稱。
- AC-113-04：hook `exit 1` → 指令**執行**。對照：加 `onFailure:"block"` → 不執行，理由含 `failed; blocking because onFailure is "block"`。
- AC-113-05：刪除。
- AC-113-06：settings 中事件名拼錯（如 `PreSkillShellComand`）時，啟動印出未知 hook 事件警告，且不靜默成功。
- AC-113-07：外掛技能同樣觸發，`command_source:"plugin"`、`command_name:"外掛:技能"`。

# 相依
- REQ-004-hooks（hook 註冊、決策語義、逾時與信任模型）
- REQ-007-skills（skill 內容載入與 inline shell 執行點）
- REQ-109-interrupt-hook（新 hook 事件的前例：payload 明確化與 fail-closed 取捨）

# 建議里程碑
M2 — 與 hooks 系統同批；屬安全把關能力，建議優先於 MCP skills（REQ-111）落地前完成。

# 開放問題
- changelog 未記載 payload 的確切欄位名與 decision 協定（exit code 與 JSON 欄位）；實作前需對照官方 hooks 文件或實測 2.1.332 行為確認。
- 「inline shell commands as it loads」的確切時點（skill 檔解析時 vs 展開進 prompt 前）未明示；本 REQ 以「執行前、展開時」為準。
- 被拒絕後 skill 本體是否仍注入模型上下文（帶標記）或整個 skill 被捨棄，changelog 未述明；本 REQ 假設「標記後繼續」。
- managed settings 對此事件的優先序與是否允許使用者層覆寫，未述明。

## CC 2.1.358 實測（sa 2027-01-01；`docs/architecture/SA-122/`）

`-p`、bwrap 斷網、loopback stub。

| 項目 | 結果 |
|---|---|
| `command_source` | `projectSettings`（專案技能與命令）、`plugin` |
| `invoked_by` | 打 `/名稱`：`user`；`Skill` 工具：`claude`；子代理預載：`other` |
| `tool_use_id` | `<id>:preamble-<序號>`（使用者觸發時中間多 `:inner`） |
| matcher | 比工具名 `Bash`（空字串、`*`、`Bash` 命中；技能名、指令文字、`Skill` 不命中） |
| `if` | 權限規則語法比指令（`Bash(/tmp/w/cmd.sh *)` 命中） |
| 觸發路徑 | 打 `/名稱`、`Skill` 工具、外掛技能、`.claude/commands`、子代理預載 |
| 與權限 | **權限先判**；不准（deny、ask、無核准）→ 不觸發 hook。hook `allow` 不能放行 |
| 多指令 | 每條各觸發一次，全部 hook 跑完才執行指令；hook 之間順序不保證。拒絕一條，其他照跑 |
| 事件順序 | 打 `/名稱`：`UserPromptSubmit` → `UserPromptExpansion` → 本事件。`Skill`：`PreToolUse` → 本事件 → `PostToolUse` |
| `disableAllHooks` | 不觸發、指令照跑 |
| `disableSkillShellExecution` | 不觸發，代入 `[shell command execution disabled by policy]` |
| 專案層 hook | `-p` 下未信任資料夾仍執行 |
| `-p` 結束碼 | 拒絕 → 0；`continue:false`（打 `/名稱`）→ 1，輸出 `Operation stopped by hook: <stopReason>`，不送請求 |
| `ask`／`defer`／`updatedInput` 理由 | `the hook asked for approval, which a skill can\'t wait for`；`the hook changed the command, which isn\'t supported here`（`defer` 同前者） |
| `prompt`／`agent` 型 | 理由 `prompt and agent hooks don\'t run on PreSkillShellCommand` |

- 附帶（D-396）：打 `/s1` **不受** `deny` `Skill(s1)` 或 `Skill` 限制（內嵌指令照跑）；`Skill` 工具則被擋。
- 未測：互動模式畫面、managed 層、MCP 來源、未信任資料夾的互動模式。

