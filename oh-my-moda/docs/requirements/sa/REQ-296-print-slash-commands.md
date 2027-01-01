# REQ-296：`-p` 下的斜線指令

**狀態：** 已採用（PM f692c20fd，2026-12-22），任務 SA-318；等 D-138、D-103 合入後實作。
**不在範圍：** `/code-review`、`/review`（D-138，REQ-276 FR-276-11）；`--disable-slash-commands`（REQ-027）；`--input-format stream-json` 輸入的斜線指令（未實測）。

# 功能描述
`ommd -p "/<名稱> …"` 要依指令種類處理：能在本機完成的直接執行，只能在終端機使用的回覆不可用，技能與自訂命令展開後送模型。現況是多數指令被當成一般訊息送給模型，使用者看到結束碼 0，會誤以為指令已執行。

# 現況（ommd 0.10.0-rc.1 實測，2026-12-22）
隔離 HOME、本機 stub、假金鑰，共 35 個 prompt，結束碼都是 0。

| 結果 | prompt |
|---|---|
| 本機執行，不送模型 | `/cost`、`/usage`、`/usage-credits`、`/output-style`、`/permissions`、`/debug` |
| **原文送給模型** | `/help`、`/exit`、`/quit`、`/config`、`/context`、`/keybindings`、`/login`、`/logout`、`/mcp`、`/permission-mode`、`/plan`、`/clear`、`/compact`、`/copy`、`/model x`、`/review`、`/run echo hi`、`/skill-doctor`、`/skill list`、`/agent list`、`/statusline`、`/stats`、`/teleport`、`/autocompact`、`/cost extra`、`/mycmd a`（自訂命令）、`/myskill x`（技能）、`/nosuch` |

- `/cost` 加 `--output-format json` 時也會送給模型；只有文字格式會攔截。
- `  /cost`（前面有空白）會在本機執行，與 CC 不同。

# Claude Code 行為（CC 2.1.355 實測，2026-12-22）
**方法：** 隔離 HOME、假端點、沒有對外網路，`claude -p "<prompt>"`。測官方指令表的全部指令（`/code-review` 除外），並測參數、大小寫、空白、stdin、JSON 等變化寫法。**結束碼一律是 0**，訊息都印在 stdout。

| 種類 | 行為 | 實測的指令 |
|---|---|---|
| 本機執行 | 印結果，不送對話請求 | `/cost`、`/usage`、`/stats`（三者輸出相同）、`/context`、`/config`（無參數印用法；`key=value` 直接設定）、`/settings`、`/mcp`、`/model [名稱]`、`/effort [等級]`、`/output-style [名稱]`、`/autocompact`、`/rename`、`/color`、`/compact`、`/clear`、`/reset`、`/new`、`/goal`（無參數）、`/recap`、`/reload-plugins`、`/reload-skills`、`/list-agents`、`/agents`、`/fast`、`/heapdump` |
| 不可用 | 印 `/<名稱> isn't available in this environment.`，不送模型 | `/help`、`/exit`、`/quit`、`/login`、`/logout`、`/plan`、`/permissions`、`/copy`、`/keybindings`、`/statusline`、`/status`、`/teleport`、`/usage-credits`、`/add-dir`、`/memory`、`/hooks`、`/resume`、`/rewind`、`/sandbox`、`/skills`、`/tasks`、`/theme`、`/vim`、`/plugin`、`/export`、`/diff`、`/btw`、`/ultrareview` 等 |
| 展開後送模型 | 送出技能或命令的本文 | 內建技能（`/init`、`/review`、`/security-review`、`/debug`、`/doctor`、`/loop`、`/run`、`/simplify` 等）、使用者技能、自訂命令、`/goal <條件>` |
| 當成一般訊息 | 原文送模型 | 不存在的名稱（`/nosuch`、`/nosuch hello`）、路徑（`/tmp/foo.txt is a file`）、`/ hello`、大小寫不符（`/COST`）、前面有空白（`  /cost`）、不在開頭（`please run /cost`） |

**2027-01-01 PM（SA-448）：** CC 2.1.358 在 `-p` 遇到不存在的斜線命令（含 `/mcp__…`），原文照送並前置一段 `system-reminder`（全文見 REQ-314 末節）。ommd 照做；命令名與可用清單依會話產生。只有訊息開頭就是 `/`、首段（到空白或換行）僅含英數與 `_ - :`、且不是既有路徑時附提醒（含大寫 `/Init`）；其他「一般訊息」情形不附（29875cbe5，見 REQ-314 末節）。

細節：
- 多餘的參數不影響判定：`/cost extra`、`/cost` 後接第二行都照常執行。
- 參數錯誤印說明，結束碼仍為 0：`/effort bogus`、`/config nosuch=1`、`/output-style nosuch`。`/compact` 沒有對話時印 `Error: No messages to compact`。
- `/clear` 的輸出為空。`/model`、`/effort` 只影響這次執行，不存成預設。
- `user-invocable: false` 的技能：不送模型，印 `This skill can only be invoked by Claude, not directly by users. Ask Claude to use the "<名稱>" skill for you.`
- prompt 從 stdin 輸入時相同（測 `/help`）。
- `--output-format json`：`subtype: "success"`，`result` 為同一段文字。本機執行的指令另有 `local_command: "<名稱>"`；不可用的指令沒有這個欄位。
- 官方文件只列出部分指令可用於 `-p`（https://code.claude.com/docs/en/headless 、https://code.claude.com/docs/en/commands ），結束碼與「當成一般訊息」的規則官方未載明，以實測為準。

# 使用者故事
作為在 CI 使用 `ommd -p` 的維護者，我希望斜線指令要不真的執行，要不明確說不可用，而不是變成一則送給模型的訊息。

# 功能需求（FR）
- **FR-296-01 判定**：prompt（參數或 stdin）的第一個字元是 `/` 時，取到第一個空白或換行為止作為名稱，大小寫須相符。前面有空白、名稱是路徑，或 CC 與 ommd 都沒有這個名稱（FR-296-06）時，當成一般訊息原文送模型。文字、`json`、`stream-json` 三種輸出格式的判定相同。
- **FR-296-02 本機執行**：`/cost`、`/usage`、`/stats`、`/context`、`/mcp`、`/output-style`、`/autocompact`、`/compact`、`/clear`、`/goal`（無參數）、`/debug`。
  - 不送對話請求；`/context` 可以送 token 計數請求。
  - 輸出內容與互動模式相同，不開選單、不等待輸入。`/mcp` 依 REQ-286。
  - `/config`：`-p` 版尚未實作，暫由 FR-296-03「不可用」處理，做好後移回本條。原阻擋條件 D-339（原樣顯示金鑰）已合入 main（PR #1056）。任何模式的 `/config` 輸出都不得含金鑰值、HTTP 標頭值、網址中的帳號密碼與查詢字串。
  - `/model`：延後到 SA-365 合入之後再做；不列入本條的本機執行清單，改由 FR-296-03「不可用」處理，做好後移回本條。
  - `/debug` 顯示偵錯狀態是 ommd 現有行為（REQ-016 FR-016-06），維持不變。
- **FR-296-03 不可用**：印 `/<名稱> isn't available in this environment.`，不送模型、不產生任何副作用。
  - 照 CC：`/help`、`/exit`、`/quit`、`/login`、`/logout`、`/plan`、`/permissions`、`/copy`、`/keybindings`、`/statusline`、`/teleport`、`/usage-credits`、`/resume`。
  - ommd 自有的指令（ommd 自訂）：`/run <命令>`、`/permission-mode`、`/skill …`、`/agent …`、`/skill-doctor`。`/run` 會直接執行 shell 命令，不得在 `-p` 開放。
  - 待做中的指令（做好後移回 FR-296-02）：`/config`（D-339 已合入，`-p` 版未做）、`/model`（等 SA-365 合入後，只影響這次執行、不寫入設定檔）。兩者在 `-p` 均印不可用、不送模型、結束碼 0。
- **FR-296-04 展開**：技能與自訂命令展開後送模型，展開方式與互動模式相同（REQ-291）。`user-invocable: false` 的技能不送模型，印上方 CC 的訊息。`/goal <條件>` 依 REQ-091。
- **FR-296-05 結束碼與輸出**：FR-296-02、03 的結果印在 stdout，結束碼 0，參數錯誤也是 0。`json`／`stream-json` 的 result 為 `subtype: "success"`、`is_error: false`，文字放在 `result`；FR-296-02 另加 `local_command`。`/code-review` 失敗時的結束碼依 D-138，不適用本條。
- **FR-296-06 尚未支援的指令與新指令**（PM 2026-12-22 修訂）：
  - CC 的內建指令或內建技能，ommd 尚未支援時，照 FR-296-03 印不可用，不送模型。這是 ommd 自訂：CC 會執行其中一部分（例如 `/effort`、`/init`），但 ommd 原文送模型會讓使用者誤以為已執行。
  - 使用者有同名的自訂命令或技能時，以自訂為準，依 FR-296-04 展開。
  - 只有 CC 與 ommd 都沒有的名稱，才當成一般訊息。
  - `/config` 與 `/model` 目前列入 FR-296-03「不可用」，等 D-339（/config）與 SA-365（/model）完成後再移回 FR-296-02 本機執行。
  - 名稱以下方「尚未支援的名稱」為準。ommd 支援其中一項時，從該清單移到對應的種類。
  - 日後新增的斜線指令，必須在清單標明屬於哪一種。沒有標明時視為不可用。
- **FR-296-07 優先序**：加上 `--disable-slash-commands` 時依 REQ-027 FR-027-04；「尚未支援的名稱」中的內建指令視同該條的內建命令名，內建技能依該條的技能規則。

## 尚未支援的名稱（FR-296-06）
取自 CC 2.1.355 實測。實作時先扣除 ommd 當時已支援的項目。
- **內建指令：** `/access`、`/add-dir`、`/advisor`、`/agents`、`/artifacts`、`/auto-mode-setup`、`/autofix-pr`、`/background`、`/big-bets`、`/branch`、`/btw`、`/buddy`、`/bug`、`/cd`、`/chrome`、`/color`、`/continue`、`/desktop`、`/diff`、`/effort`、`/export`、`/fast`、`/feedback`、`/focus`、`/fork`、`/heapdump`、`/hooks`、`/ide`、`/import`、`/install-github-app`、`/install-slack-app`、`/list-agents`、`/memory`、`/mobile`、`/new`、`/passes`、`/plugin`、`/powerup`、`/privacy-settings`、`/project`、`/radio`、`/rate-limit-options`、`/recap`、`/reload-plugins`、`/reload-skills`、`/remote-control`、`/remote-env`、`/rename`、`/reset`、`/restart`、`/rewind`、`/sandbox`、`/schedule`、`/scroll-speed`、`/settings`、`/setup-bedrock`、`/setup-vertex`、`/skills`、`/status`、`/stickers`、`/stop`、`/subtask`、`/tags`、`/tasks`、`/terminal-setup`、`/theme`、`/tui`、`/ultrareview`、`/upgrade`、`/vim`、`/voice`、`/web-setup`、`/workflows`。
- **內建技能：** `/batch`、`/claude-api`、`/dataviz`、`/deep-research`、`/doctor`、`/fewer-permission-prompts`、`/init`、`/insights`、`/loop`、`/plugin-authoring`、`/run-skill-generator`、`/security-review`、`/simplify`、`/team-onboarding`、`/update-config`、`/verify`、`/workflow-authoring`。
- 測試環境的 CC 沒有啟用、因此原文送模型的名稱（例如 `/pr-comments`、`/design`、`/ultraplan`）不列入，當成一般訊息。

# 非功能需求（NFR）
- NFR-296-01：本機執行與不可用的指令，不得需要金鑰或網路（`/context` 的計數除外；計數失敗時改用估算）。
- NFR-296-02：判定表只有一份，互動與 `-p` 共用，每個指令一行（AGENTS.md 模組化規則）。

# 驗收條件（AC）
以 stub 計算對話請求數，隔離 HOME、假金鑰。
- AC-296-01：FR-296-02 的每個指令，文字與 `json` 格式各一次 → 對話請求 0 次，結束碼 0；`json` 含 `local_command`。
- AC-296-02：FR-296-03 的每個指令（含 `/config` 與 `/model`）→ stdout 為 `/<名稱> isn't available in this environment.`，請求 0 次，結束碼 0；`json` 沒有 `local_command`。
- AC-296-03：`/run touch m1` → `m1` 未建立，請求 0 次。
- AC-296-04：`/nosuch hello`、`/tmp/foo.txt is a file`、`/ hello`、`/COST`、`  /cost`、`please run /cost` → 各 1 次請求，使用者訊息為原文。
- AC-296-05：`/cost extra`、`/cost` 換行後接文字 → 請求 0 次，輸出與 `/cost` 相同。
- AC-296-06：自訂命令 `/mycmd a b`、技能 `/myskill x` → 各 1 次請求，內容含本文與參數；`user-invocable: false` 的技能 → 0 次請求，印說明。
- AC-296-07：`echo "/help" | ommd -p` → 同 AC-296-02。
- AC-296-08：`/model <名稱>` → 印不可用，請求 0 次；`/output-style nosuch` → 印可用清單，結束碼 0。
- AC-296-09：沒有設定金鑰時，`/cost`、`/help` 仍可完成，結束碼 0。
- AC-296-10（FR-296-06）：
  - 沒有同名自訂時，「尚未支援的名稱」逐一執行，至少含 `/memory`、`/hooks`、`/effort high`、`/init` → 同 AC-296-02。
  - 建立自訂命令 `memory` 與技能 `init` 後，`/memory a`、`/init` → 各 1 次請求，內容為自訂的本文（`/memory` 含參數），不印不可用。
  - `/nosuch`、`/pr-comments` → 各 1 次請求，使用者訊息為原文。

- AC-296-11（D-339）：設定含假的 `model.api_key`、HTTP hook 標頭值與帶帳密的端點網址，互動輸入 `/config` → 畫面不含這三個值。對照：非機密欄位（例如模型名稱）照常顯示。

# PM 裁決（2026-12-22，f692c20fd）
- **OQ-1：`/permissions`、`/usage-credits` 改為不可用。** ommd 現在會在本機執行，依據是 REQ-013 FR-013-05 與 REQ-081 FR-081-06；CC 2.1.355 兩者都不可用。**裁決：照 CC**，那兩條已同步修訂。
- **OQ-2：ommd 自有指令在 `-p` 一律不可用。** **裁決：同意**，如 FR-296-03。

# 相依
- REQ-003（指令清單）、REQ-027、REQ-091、REQ-276、REQ-286、REQ-291。
- 自訂命令與技能的展開等 D-103；D-138 先做時，建議就使用 NFR-296-02 的判定表。

# 建議里程碑
開放線，P2／M。

# 變更紀錄
- 2026-12-31：D-339 已合入，更新 `/config` 的狀態並加遮蔽要求與 AC-296-11（backlog D-339「REQ 由 sa 補」）。
- 2026-12-22：初版（SA）。
- 2026-12-22：PM 採用（SA-318）。FR-296-06 改為尚未支援的 CC 指令與技能印不可用、同名自訂優先；新增名稱清單與 AC-296-10；寫入 OQ-1、OQ-2 裁決（SA，依 f692c20fd）。
