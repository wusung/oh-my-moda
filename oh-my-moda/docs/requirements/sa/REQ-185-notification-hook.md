# 功能說明

Claude Code 提供 **`Notification` hook event**：Claude Code 發出通知時觸發，matcher 以 `notification_type` 過濾；hook 不可阻擋通知、exit code 與 stderr 被忽略、`systemMessage`／`continue` 被丟棄，但 hook 可回傳通用輸出欄位 **`terminalSequence`**，由 Claude Code 代為寫入終端（用於桌面通知、視窗標題、鈴聲）。本 REQ 規格化 ommd 對齊：新增 `Notification` hook 事件，並為所有 ommd hook 事件實作 `terminalSequence` 輸出欄位。

ommd 現況：hooks 僅支援 `PreToolUse`／`Stop`（`crates/oh-my-moda-hooks/src/hook.rs`），無 Notification 事件、無 `terminalSequence` 輸出、無任何通知機制；使用者在 ommd 等待權限確認或閒置等待時無法被通知（桌面通知／終端鈴）。

【來源: https://code.claude.com/docs/en/hooks（2026-12-05 讀取）】

# 使用者故事

作為 ommd 使用者，我在離開終端等待 ommd 完成長任務或等待我回覆權限提示時，希望能被通知（桌面通知／終端鈴／視窗標題），而不必回到終端前反覆查看；且我希望用 ommd 既有的 settings hooks 機制設定通知（與 Claude Code 相同語法），不需另學一套。

# 功能需求 (FR)

- FR-185-01：**新增 `Notification` hook 事件**：ommd 在以下時機觸發 `Notification`：
  - `permission_prompt`：權限提示（含 tool use 與 sandbox 網路請求）等待使用者約 6 秒後（計時起點＝提示出現；每次按鍵延後計時）。
  - `idle_prompt`：ommd 完成回應且使用者約 60 秒內無輸入；且無背景 agent 仍在執行；使用者於 wait-for-limit 等待中不觸發（對應 CC 語意）。
  - `elicitation_dialog`／`elicitation_url_dialog`／`elicitation_complete`／`elicitation_response`（MCP elicitation，若 ommd 支援 MCP elicitation；見 OQ-2）。
  - `auth_success`／`auth_storage_failure`（若 ommd 實作互動式登入；見 OQ-3）。
  - `agent_needs_input`／`agent_completed`／`quota_auto_resume_*`／`plugin_notification`：v1 不觸發（見非目標），事件名稱保留。
- FR-185-02：**matcher 語意**（與 CC 相同）：`Notification` 的 matcher 比對 `notification_type`。`A-Za-z0-9_- ,|` 字元集 → 精確字串或以 `|`／`,` 分隔的清單（可有空白）；其餘字元 → 不錨定 regex（JS `RegExp.test` 語意，ommd 以 Rust regex 對應，注意文件化差異，OQ-5）；空字串／`*`／缺省 → 全數匹配。
- FR-185-03：**輸入 JSON**：除 ommd 既有 hook 共通欄位（`session_id`、`transcript_path`、`cwd`、`hook_event_name: "Notification"` 等 ommd 現有 schema）外，新增 `message`（通知內文）、`title`（選填）、`notification_type`。範例：
  `{"session_id":"…","cwd":"…","hook_event_name":"Notification","message":"Claude needs your permission","notification_type":"permission_prompt"}`
- FR-185-04：**不可阻擋**：`Notification` hook 的 exit code 與 stderr 一律忽略；不得因 hook 失敗／逾時而影響主流程（逾時依 REQ-004 FR-004-06；逾時＝放棄本次 hook 輸出）。`systemMessage`／`continue` 欄位被丟棄。
- FR-185-05：**`terminalSequence` 通用輸出欄位**：所有 ommd hook 事件（`PreToolUse`、`Stop`、`Notification`，及未來事件）的 JSON 輸出可含 `terminalSequence`（字串）。規則：
  - 白名單：OSC `0`／`1`／`2`（視窗／圖示標題）、OSC `9`（iTerm2/ConEmu/Windows Terminal/WezTerm 通知，含 `9;4` 工作列進度）、OSC `99`（Kitty）、OSC `777`（urxvt/Ghostty/Warp）、bare BEL；可分別以 BEL 或 ST（ESC `\`）結尾。
  - 其餘一律拒絕：`terminalSequence` 含白名單外位元組（CSI、OSC 8、OSC 52、OSC 1337、OSC palette…）→ **整個欄位被忽略**（不執行、不報錯、不部分執行）。
  - 僅在互動 session 且終端 interface 開啟時由 ommd 代為寫入 stdout；非互動（`-p`／SDK）模式忽略；`async`／`asyncRewake` hook 忽略。
  - 不寫入 `/dev/tty`（hook 環境無 `/dev/tty`）；由 ommd 序列化輸出，避免與 TUI 重繪交錯。
- FR-185-06：**與既有設定整合**：`Notification` 事件登記於 ommd settings 的 `hooks` 區（與 `PreToolUse`／`Stop` 同一個 `matcher`＋hook 陣列結構）；`hooks` 讀取順序、managed settings 停用（如 REQ-167 `allowManagedHooksOnly` 語意）等既有規則自動適用，本 REQ 不另立例外。
- FR-185-07：**文件**：hooks 文件補 `Notification` 事件（matcher 表、輸入欄位、範例：`jq -nc --arg seq "$(printf '\033]777;notify;%s;%s\007' "ommd" "$body")" '{terminalSequence:$seq}'`）、`terminalSequence` 白名單與互動限制、tmux（`set -g allow-passthrough on`，3.4+ 用 `all`）與 GNU screen（背景視窗序列送不出）說明。

# 非功能需求

- NFR-185-01：**無注入風險**：`terminalSequence` 白名單外位元組整體拒絕；hook 輸出不得使 ommd 代寫任意控制序列。
- NFR-185-02：**無靜默失敗**：hook 輸出未通過白名單時，debug log（`OMD_DEBUG`）記錄一行 `terminalSequence rejected`（不含序列內容）；正常路徑不產生噪音。
- NFR-185-03：**效能**：`Notification` 不阻塞通知發送路徑；hook 於背景執行，逾時即棄。
- NFR-185-04：**不新增依賴**：v1 不引入桌面通知函式庫（notify-send／osascript／windows toast），通知一律經由終端逃逸序列由終端模擬器呈現。

# 非目標（本 REQ 不做）

- `quota_auto_resume_fired/stale/disabled`、`agent_needs_input`、`agent_completed`、`plugin_notification` 型別（需後續能力層支撐，另立 REQ）。
- `StopFailure` 事件（可另立 REQ；其 `terminalSequence` 支援由本 REQ 的 FR-185-05 通用機制自動涵蓋，但事件本身不在本 REQ）。
- `Notification` 之 `if` 過濾欄位（CC 對此事件不支援 `if`）；managed hooks 限制沿用 REQ-167。
- ommd 桌面通知偏好設定（`preferredNotifChannel` 等價物）、`notifications_disabled` 語意：本 REQ 只保證 hook 一定觸發，不控制使用者是否看到通知。

# 驗收條件（可測試）

- AC-185-01：settings 註冊 `Notification` hook（matcher `permission_prompt`），ommd 於權限提示出現且使用者 ~6 秒未輸入後觸發該 hook；hook 收到 stdin JSON 含 `hook_event_name="Notification"`、`notification_type="permission_prompt"`、`message` 非空、`cwd` 正確。
- AC-185-02：matcher `auth_success` 不匹配 `permission_prompt` 事件（不觸發）；matcher 缺省／`*` 匹配全部 permission/idle 事件；matcher `idle_prompt|permission_prompt` 兩者皆匹配。
- AC-185-03：hook exit 2 且 stderr 有文字 → 通知照常完成、主流程無阻塞、stderr 不回寫給模型。
- AC-185-04：hook 輸出 `{"terminalSequence":"\u001b]777;notify;t;b\u0007"}` → ommd 將該位元組序列寫出至終端（測試：假 TTY 捕捉 stdout，逐位元組比對）。
- AC-185-05：hook 輸出 `{"terminalSequence":"\u001b[2J"}`（CSI，白名單外）→ 整個欄位被忽略（stdout 無該序列）、exit 0、debug log 有 `terminalSequence rejected`。
- AC-185-06：`-p`（非互動）模式與 `async` hook：`terminalSequence` 不寫出；`systemMessage` 不顯示。
- AC-185-07：ommd 文件含 tmux `allow-passthrough`、screen 限制說明（grep 文件驗證）。

# 開放問題（2026-12-05 全數裁決）

- OQ-1【PM，已裁決 2026-12-05】：v1 同步實作 `idle_prompt`（計時器於回合結束後啟動、新輸入即清除）。v1 = `permission_prompt` + `idle_prompt`。
- OQ-2【PM，已裁決 2026-12-05】：不納入（`elicitation_*` 等待 ommd MCP elicitation 支援度，另立 REQ）。OQ-3【PM，已裁決 2026-12-05】：不納入。
- OQ-4【PM，已裁決 2026-12-05】：固定秒數對齊 CC（permission_prompt ~6s、idle_prompt ~60s），不新增 `OMD_NOTIFICATION_IDLE_SECS` 等設定鍵。
- OQ-5【PM，已裁決 2026-12-05】：接受並文件化——matcher regex 以 Rust `regex` crate 實作（不支援 lookahead/lookbehind），與 JS `RegExp` 差異於文件載明。
- OQ-6【PM，已裁決 2026-12-05】：沿用 REQ-167（`allowManagedHooksOnly` 等 managed hooks 語意），不另訂 `OMD_CONFIG` 之外的來源規則。
- OQ-7【PM，已裁決 2026-12-05】：`title` 選填；缺省時由 hook 自行決定，與 CC 一致。

# 相依

- REQ-004／REQ-030（hooks 基礎）、REQ-137（`onFailure: "block"`，Notification 不適用但共用 hook 執行器）、REQ-167（managed hooks 啟用語意）、REQ-154（互動 TUI 與 echo/TTY 判斷）、REQ-161（channels，通知的另一條路徑，本 REQ 不取代）
- 程式碼：`crates/oh-my-moda-hooks/src/hook.rs`（事件擴充、`terminalSequence` 輸出解析）、`crates/oh-my-moda-cli`（觸發點：權限提示、回合結束計時）

# 建議里程碑

M3（PM 2026-12-05 裁決；SA-185，佇列：SA-184 之後、SA-182 之前）；排在 hooks 基礎（REQ-004／REQ-030）之後。本 REQ 僅為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示「study Claude Code 功能，挑尚未有 REQ 的功能區」；Notification hook 與 `terminalSequence` 為既有總表未列、ommd 未實作之功能。CC 行為依 code.claude.com/docs/en/hooks（2026-12-05 讀取）：`Notification` 事件於 Claude Code 發通知時觸發，matcher 比對 notification_type（`permission_prompt`、`idle_prompt`、`auth_success`、`auth_storage_failure`、`elicitation_dialog`、`elicitation_url_dialog`、`elicitation_complete`、`elicitation_response`、`agent_needs_input`、`agent_completed`、`quota_auto_resume_fired`／`_stale`／`_disabled`（v2.1.234+）、`plugin_notification`）；輸入含 `message`、選填 `title`、`notification_type`；不可阻擋（exit code／stderr 忽略）；`systemMessage`／`continue` 丟棄；`terminalSequence`（OSC 0/1/2/9/99/777＋BEL，BEL 或 ST 結尾）由 CC 於互動 session 代為輸出，非互動／async 忽略，白名單外整體忽略。
- 2026-12-05（修訂）：PM 採用並登錄 backlog 為 SA-185（M3，佇列：SA-184 之後、SA-182 之前）。OQ 全數裁決回填：OQ-1 v1 = `permission_prompt` + `idle_prompt`（固定秒數，計時器於回合結束後啟動、新輸入即清除）；OQ-2／OQ-3 不納入（`elicitation_*`／`auth_*` 另議）；OQ-4 固定秒數對齊 CC，不新增設定鍵；OQ-5 Rust `regex` crate，文件化與 JS `RegExp` 差異；OQ-6 沿用 REQ-167 managed hooks 語意；OQ-7 `title` 選填。
- 2026-12-22（SA；PM 指示）：FR-185-04 的逾時改為依 REQ-004 FR-004-06（D-112）。
