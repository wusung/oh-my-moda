# 功能說明
Claude Code 2.1.337（2026-12-04）新增：執行中的 skill 可「Run in background」——在 Desktop、cloud（claude.ai/code）與 Remote Control 三個表面，使用者可將正在執行的 skill 轉為背景執行；第三方 provider 不適用；skill frontmatter 可用 `background: false` 強制該 skill 留在對話中。本 REQ 規範 ommd 對應的「skill 背景化」語意與 `background` frontmatter 的解析與執行約束。

# Claude Code 行為（來源）
Claude Code changelog，2.1.337（2026-12-04），Added 節，逐字原文：

> "Run in background" for a running skill in Desktop/cloud/Remote Control (except third-party providers; `background: false` frontmatter keeps it in the conversation)

【來源: https://code.claude.com/docs/en/changelog（2.1.337, 2026-12-04）】

補充脈絡（不改寫來源語意）：
- 來源只明示三件事：(1) 對象是「執行中的 skill」（running skill），不是任意工具呼叫或 subagent；(2) 適用表面為 Desktop／cloud／Remote Control 三者，且第三方 provider 除外；(3) skill frontmatter 的 `background: false` 可強制留在對話中。
- 來源未說明：背景化的觸發者（使用者按鈕？模型自行決定？）、背景化後主對話與 skill 的通訊方式、skill 完成後的通知形式、`background` frontmatter 的預設值與型別（明示僅有 `false` 有意義）、`true` 是否合法、背景化後 skill 的 transcript 歸屬、與 subagent／`--fork-session` 的關係、Interrupt 語義。全部列為開放問題，不自行發明。
- 「background: false frontmatter keeps it in the conversation」是來源明示的唯一硬性邊界：`background: false` 的 skill 不得被背景化，即使表面支援、即使使用者要求。
- 本功能與「背景 agent／背景會話」（REQ-036、REQ-062、REQ-084）同屬背景執行家族，但作用物件不同：本 REQ 是「正在執行中的 skill 本體」轉背景；背景會話是整體會話層級。兩者可共享背景任務基礎設施，但語義不可混同。
- 與 REQ-088（/loop 排程）無關；`/loop` 是排程觸發，本功能是將已開始的 skill 執行移離主對話。
- 與 REQ-111（MCP-provided skills）的關係：來源未排除 MCP skill，是否適用列為開放問題。
- ommd 目前無 Desktop／claude.ai cloud／Remote Control 表面；對應表面與對 ommd 的可行性見「開放問題」與「建議里程碑」。

# 使用者故事
作為在長時間 skill（如大型重構、批次遷移、全量測試）執行時不想被阻塞的使用者，我希望能把正在跑的 skill 丟到背景，讓主對話繼續進行其他工作，並在 skill 完成時收到通知；若某個 skill 的結果必須逐步呈現在對話中（例如互動式引導），我希望 skill 作者能以 frontmatter 宣告 `background: false`，讓它絕不被背景化。

# 功能需求 (FR)
- **FR-143-00（2027-01-01）：** `context: fork` 的技能在互動模式**預設背景執行**；`background` 為假值時在呼叫回合等結果。`-p`、`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`、同一技能前次仍在跑、排程任務以該技能為 prompt 時，一律等結果（後兩項僅官方文件，未實測）。
- FR-143-01：ommd 必須能解析 skill frontmatter 的 `background` 欄位；唯一被來源賦予語義的值為 `false`（boolean）。`background: false` 的 skill 在任何情境下不得被背景化，一律留在原對話中執行。
- FR-143-02：未宣告 `background` 的 skill，允許在「支援背景執行的表面」被背景化；不支援背景執行的執行環境不得提供背景化入口，也不得因此報錯或改變 skill 的前景行為。
- FR-143-03：執行中的 skill 被背景化後，主對話必須可繼續接受使用者輸入；該 skill 的剩餘工作轉為背景任務，skill 完成（成功／失敗／中斷）時必須產生可觀測的終態通知（可併入既有背景任務通知機制，如 REQ-112 所對應的 `/tasks` 或等價機制），不得靜默消失。
- FR-143-04：第三方 provider（非 Anthropic 第一方端點）下不得提供背景化；若使用者要求，必須明確拒絕並說明原因（對應來源 "except third-party providers"）。
- FR-143-05：對 `background: false` 的 skill 要求背景化時，必須拒絕並在對話中給出可讀原因；不得靜默背景化，也不得退化為「先背景化再被中斷」。
- FR-143-06：`background` 接受 `true`／`false`／`yes`／`no`／`on`／`off`／`1`／`0`（不分大小寫、可帶引號）。只有假值（`false`／`no`／`off`／`0`）停用背景；其他值（含空值、無法辨識）照預設背景，不警告（CC 實測）。
- FR-143-07：背景化不得改變 skill 的工具權限、hook 規則、settings 繼承或沙箱邊界；背景化僅改變執行位置（前景 ↔ 背景），不改變能力邊界。

# 非功能需求
- NFR-143-01：背景化交接（handoff）不得遺失 skill 已產生的輸出或中間狀態；背景化瞬間已輸出到對話的內容保持原樣。
- NFR-143-02：背景化操作本身為低延遲控制平面操作（目標 < 1 秒完成交接），不等待 skill 剩餘工作完成。
- NFR-143-03：背景化 skill 的資源使用（子程序／token）須可被既有背景任務治理機制觀測與限制；不得因背景化而繞過額度或速率限制。
- NFR-143-04：`background: false` 的拒絕訊息不得洩漏內部實作細節（如內部任務 ID 結構），僅需說明「此 skill 宣告不可背景化」。

# 驗收條件（可測試）
- AC-143-01：frontmatter 含 `background: false` 的 skill，在支援背景化的表面觸發背景化 → 拒絕；skill 全程留在對話中；對話中出現可讀的拒絕原因。
- AC-143-02：未宣告 `background` 的 skill，在支援背景化的表面觸發背景化 → skill 轉入背景且主對話可立即接受下一則輸入；skill 完成後出現完成通知，且通知可被 `/tasks`（或 ommd 對應物，見 REQ-112）列出並查得終態（success／failed／interrupted）。
- AC-143-03：third-party provider 設定下，背景化入口不可用或被拒絕且原因明確；不產生任何孤兒背景任務。
- AC-143-04：互動模式、`context: fork`：`background: no` → 呼叫回合拿到結果；只改成 `yes` → 回「launched … running in the background」，完成後另有通知。
- AC-143-05：背景化前後比對同一 prompt 的工具呼叫集合與 hook 觸發集合，允許差異為零（背景化僅移動執行位置，不擴張或縮減能力）。
- AC-143-06：`-p`／非互動模式下（無互動表面），背景化不被提供；呼叫相關控制路徑回明確錯誤而非 hang 或靜默忽略。備註：若 PM 裁決 ommd 無背景表面可對應，本 AC 改為「確認無任何背景化入口且 frontmatter 解析仍執行」。

# 開放問題（待確認，不自行決定）
- CC 的 Desktop／cloud／Remote Control 三表面對應到 ommd 的什麼表面？ommd 目前僅有 terminal 互動與 `-p` 非互動；是否 1:1 對應「本機互動式 TUI」與「非互動」兩類，或 ommd 根本無對應表面而整個 FR 僅作 PARITY 紀錄？需 PM／Lead 裁決。
- 背景化由誰觸發：使用者顯式操作（按鈕／快捷鍵／指令）或模型可自行呼叫？來源只說 "a running skill" 可 Run in background，未載明觸發者。
- `background` 與其他 frontmatter 的優先序（預設值與合法值已定，見 FR-143-06）。
- 背景化後 skill 的 transcript 歸屬：併入主會話 transcript？獨立 transcript？與 `--fork-session`／subagent transcript 的關係。
- 背景化 skill 的 Interrupt 語義：Ctrl+C／Interrupt hook（REQ-109）作用於主對話還是背景 skill？payload 的 person/session/system 三值如何歸屬。
- MCP-provided skills（REQ-111）是否適用 `background` frontmatter；第三方 provider 的判定準則（以 `OMMD_BASE_URL` 指向非 Anthropic 端點為準？含 Bedrock／Vertex／Foundry 嗎——來源說 except third-party providers，但 Bedrock/Vertex 是否算 first-party 未明）。
- ommd 無背景任務基礎設施時的落地路徑：先立 REQ 佔位 M3，待 REQ-062／REQ-084 落地後再實作，或 OMMD 永不支援（PARITY 除外）。
- 完成通知的呈現形式（系統通知、對話內插入、或僅 `/tasks` 可查）。

# 相依
- REQ-007-skills.md（skill 定義、frontmatter 解析基礎）
- REQ-112-session-tasks.md（`/tasks` 與背景工作觀測）
- REQ-088-loop-scheduled-tasks.md（排程是另一種背景化，概念相鄰、不重複定義）
- REQ-036-background.md、REQ-062-background-session-commands.md、REQ-084-agent-view.md（背景任務／背景會話基礎設施）
- REQ-109-interrupt-hook.md（背景化 skill 的中斷語義）
- REQ-111-mcp-skills.md（MCP skill 是否適用）
- REQ-142-sendfeedback-tool.md（同批次 changelog 來源，無功能依賴）

# 建議里程碑
M3 — 依賴背景任務基礎設施與（對應 CC 的 Desktop/cloud/Remote Control 之）執行表面；ommd 現階段無對應表面，建議先列管 PARITY，待背景任務基礎設施落地後再排程。實際排程由 PM 依 backlog 決定。

# CC 2.1.358 實測與官方文件（sa 2027-01-01，`docs/architecture/REQ-143/`）

官方 skills 文件：`background` 僅適用於 `context: fork`，預設 `true`；「Boolean fields accept `yes`, `no`, `on`, `off`, `1`, and `0` in any letter case, in addition to `true` and `false`.」背景 fork 使用背景子代理的較窄工具集，其編輯不在 checkpoint 內。

| 互動模式（Skill 工具呼叫） | 結果 |
|---|---|
| 未宣告、`true`、`yes`、`maybe`、空值 | `launched (forked execution, running in the background)`，之後有 task-notification |
| `false`、`"false"`、`no`、`off`、`0` | `completed (forked execution)`，結果在同一回合 |
| 未宣告＋`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` | 同一回合 |
| `-p`（任何值） | 同一回合 |

- 本節取代上文「唯一有語義的值是 `false`（boolean）」與「`-p` 回明確錯誤」的推定：`-p` 只是改為前景。
- 「Run in background」按鈕屬 Desktop／cloud／Remote Control，與上述 fork 預設背景是兩件事。
- REQ-151 為本 REQ 的重複檔（SA-152 解除條件，待 pm 標記）。
- 布林寫法的完整實測見 REQ-007。
