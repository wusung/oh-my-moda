# REQ-296：`-p` 下的斜線指令

**狀態：** 待 PM 採用（SA，2026-12-22；依 PM c65bd5b20）。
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
- **FR-296-01 判定**：prompt（參數或 stdin）的第一個字元是 `/` 時，取到第一個空白或換行為止作為名稱，大小寫須相符。前面有空白、名稱不存在，或名稱是路徑時，當成一般訊息原文送模型。文字、`json`、`stream-json` 三種輸出格式的判定相同。
- **FR-296-02 本機執行**：`/cost`、`/usage`、`/stats`、`/context`、`/config`、`/mcp`、`/model`、`/output-style`、`/autocompact`、`/compact`、`/clear`、`/goal`（無參數）、`/debug`。
  - 不送對話請求；`/context` 可以送 token 計數請求。
  - 輸出內容與互動模式相同，不開選單、不等待輸入。`/config`、`/mcp` 依 REQ-286。
  - `/model <名稱>` 只影響這次執行，不寫入設定檔。
  - `/debug` 顯示偵錯狀態是 ommd 現有行為（REQ-016 FR-016-06），維持不變。
- **FR-296-03 不可用**：印 `/<名稱> isn't available in this environment.`，不送模型、不產生任何副作用。
  - 照 CC：`/help`、`/exit`、`/quit`、`/login`、`/logout`、`/plan`、`/permissions`、`/copy`、`/keybindings`、`/statusline`、`/teleport`、`/usage-credits`、`/resume`。
  - ommd 自有的指令（ommd 自訂）：`/run <命令>`、`/permission-mode`、`/skill …`、`/agent …`、`/skill-doctor`。`/run` 會直接執行 shell 命令，不得在 `-p` 開放。
- **FR-296-04 展開**：技能與自訂命令展開後送模型，展開方式與互動模式相同（REQ-291）。`user-invocable: false` 的技能不送模型，印上方 CC 的訊息。`/goal <條件>` 依 REQ-091。
- **FR-296-05 結束碼與輸出**：FR-296-02、03 的結果印在 stdout，結束碼 0，參數錯誤也是 0。`json`／`stream-json` 的 result 為 `subtype: "success"`、`is_error: false`，文字放在 `result`；FR-296-02 另加 `local_command`。`/code-review` 失敗時的結束碼依 D-138，不適用本條。
- **FR-296-06 新指令**：日後新增的斜線指令，必須在清單標明屬於哪一種。沒有標明時視為不可用。CC 有而 ommd 沒有的指令視為名稱不存在。
- **FR-296-07 優先序**：加上 `--disable-slash-commands` 時依 REQ-027 FR-027-04。

# 非功能需求（NFR）
- NFR-296-01：本機執行與不可用的指令，不得需要金鑰或網路（`/context` 的計數除外；計數失敗時改用估算）。
- NFR-296-02：判定表只有一份，互動與 `-p` 共用，每個指令一行（AGENTS.md 模組化規則）。

# 驗收條件（AC）
以 stub 計算對話請求數，隔離 HOME、假金鑰。
- AC-296-01：FR-296-02 的每個指令，文字與 `json` 格式各一次 → 對話請求 0 次，結束碼 0；`json` 含 `local_command`。
- AC-296-02：FR-296-03 的每個指令 → stdout 為 `/<名稱> isn't available in this environment.`，請求 0 次，結束碼 0；`json` 沒有 `local_command`。
- AC-296-03：`/run touch m1` → `m1` 未建立，請求 0 次。
- AC-296-04：`/nosuch hello`、`/tmp/foo.txt is a file`、`/ hello`、`/COST`、`  /cost`、`please run /cost` → 各 1 次請求，使用者訊息為原文。
- AC-296-05：`/cost extra`、`/cost` 換行後接文字 → 請求 0 次，輸出與 `/cost` 相同。
- AC-296-06：自訂命令 `/mycmd a b`、技能 `/myskill x` → 各 1 次請求，內容含本文與參數；`user-invocable: false` 的技能 → 0 次請求，印說明。
- AC-296-07：`echo "/help" | ommd -p` → 同 AC-296-02。
- AC-296-08：`/model <名稱>` 執行後，設定檔沒有改變；`/output-style nosuch` → 印可用清單，結束碼 0。
- AC-296-09：沒有設定金鑰時，`/cost`、`/help` 仍可完成，結束碼 0。

# 待裁決（PM）
- **OQ-1：`/permissions`、`/usage-credits` 改為不可用。** ommd 現在會在本機執行，依據是 REQ-013 FR-013-05 與 REQ-081 FR-081-06；CC 2.1.355 兩者都不可用。SA 建議照 CC，並同步修訂那兩條；若有腳本依賴 `-p "/permissions"`，也可以保留為例外。
- **OQ-2：ommd 自有指令在 `-p` 一律不可用。** CC 沒有對應，SA 建議如 FR-296-03。

# 相依
- REQ-003（指令清單）、REQ-027、REQ-091、REQ-276、REQ-286、REQ-291。
- 自訂命令與技能的展開等 D-103；D-138 先做時，建議就使用 NFR-296-02 的判定表。

# 建議里程碑
開放線，P2／M。

# 變更紀錄
- 2026-12-22：初版（SA）。
