# 功能說明
當以 wrapper script 啟動 Claude Code 時（例如 moda／herdr 啟動 ommd），ommd 在本地 session 結束時應印出一行 resume hint，告知使用者如何恢復該 session；且 wrapper 可用環境變數 `CLAUDE_CODE_RESUME_HINT_COMMAND` 指定 hint 中顯示的指令名稱，使 hint 指向 wrapper 自己的 resume 子命令，而非底層 binary。

# Claude Code 行為（來源）
Claude Code 2.1.323（2026-11-12）changelog，Added 節，逐字原文：

> Added `CLAUDE_CODE_RESUME_HINT_COMMAND`, which a program that starts Claude Code can set to have the exit hint name its own resume command

【來源: https://code.claude.com/docs/en/changelog（2.1.323, 2026-11-12，日期取自 GitHub releases API）】

Claude Code environment variables 文件（2026-12-05 讀取），`CLAUDE_CODE_RESUME_HINT_COMMAND` 逐字條目：

> In a wrapper script that starts Claude Code, set this to the name you type to run the wrapper, such as `mytool`. A local session then prints `mytool --resume <session-id>` at exit in place of `claude --resume <session-id>`. Claude Code ignores a name that doesn't match `^\w[\w-]*$`. It also ignores the variable in a settings file's `env` block. Requires Claude Code v2.1.323 or later

【來源: https://code.claude.com/docs/en/env-vars（2026-12-05 讀取）】

補充脈絡（不改寫來源語意，下列各項來源未載明，列為開放問題，不自行發明）：
- 來源未載明 hint 的精確版面（是否獨立一行、是否含前綴文字）、輸出通道（stdout／stderr）、是否僅限 TTY、`-p` 非互動模式是否印出、hint 是否計入 API 請求（本 REQ 直接訂為零請求，屬 ommd 自主設計而非 CC 規格）。
- ommd 現況：互動結束路徑（EOF break、`/exit`、`/quit`）僅在 EOF 路徑印 `Goodbye!`（`crates/oh-my-moda-cli/src/main.rs`），不印出任何 resume 指引；session id 由 session store（`<session-id>.json`）持有，hint 可直接取得。
- ommd 的實際使用場景即 wrapper（moda／herdr 以子行程啟動 ommd），與本環境變數的設計目的完全對應。

# 使用者故事
作為以 wrapper 啟動 ommd 的使用者（或 wrapper 的維護者），當我結束一個互動 session 時，我希望看到一行可直接複製執行的 resume 指令——若我是透過 wrapper 使用，該指令應是 wrapper 的子命令而非底層 `ommd`，以便下次直接以同一 wrapper 恢復 session。

# 功能需求 (FR)

- FR-170-01：互動式本地 session 正常結束時（`/exit`、`/quit`、stdin EOF），若該 session 有持久化（未設 `--no-session-persistence`）且存在 session id，必須在現有結束輸出之後印出一行 resume hint：`ommd --resume <session-id>`；`<session-id>` 必須是該 session 的真實 UUID，且可直接作為 `ommd --resume <session-id>` 的參數恢復該 session。
- FR-170-02：hint 為單一行純文字：`<command> --resume <session-id>`，不得含 ANSI 顏色或游標控制序列，不得換行拆分。
- FR-170-03：非互動模式（`-p`／`--print`）結束時不得印出 hint。
- FR-170-04：`--no-session-persistence` 或 session id 缺失時不得印出 hint（沒有可恢復的 session，不得印出無法使用的指令）。
- FR-170-05：環境變數 `CLAUDE_CODE_RESUME_HINT_COMMAND` 設定且其值符合 `^\w[\w-]*$`（與 CC 文件逐字一致）時，hint 改印 `<該值> --resume <session-id>`，不得出現 `ommd --resume`。
- FR-170-06：`CLAUDE_CODE_RESUME_HINT_COMMAND` 的值不符合 `^\w[\w-]*$`（含含空白、路徑分隔符、shell 元字元、空字串）時，整個變數視為未設定，印預設 `ommd --resume <session-id>`；不得報錯、不得中斷退出流程、不得部分套用。
- FR-170-07：`CLAUDE_CODE_RESUME_HINT_COMMAND` 僅自真實行程環境讀取；settings 檔（user／project／local／managed）`env` 區塊中的同名鍵一律忽略（與 CC 行為一致；對齊 FR-169-10 之 settings-env 排除模式）。
- FR-170-08：hint 的產生不得觸發任何模型請求、網路請求或檔案寫入（純字串格式化）。
- FR-170-09：hint 不得含任何憑證、token、session transcript 內容或環境變數值（白名單：wrapper 指令名 + `--resume` + session id）。
- FR-170-10：hint 印出與否及內容不得改變 session 的退出碼；hint 印出失敗（例如 stdout 已關閉）不得使退出流程 panic 或改變退出碼。
- FR-170-11：對 `-p`、SDK／嵌入式路徑以外的互動 session，`Goodbye!` 現有輸出保留；hint 接在其後（順序固定：先 `Goodbye!`（若有）後 hint），不得取代或移除既有輸出。

# 非功能需求
- NFR-170-01：零額外延遲：hint 僅做字串格式化，不得引入 I/O（不讀設定檔、不探測網路、不查版本）。
- NFR-170-02：零 token 成本（對應 FR-170-08），可由 mock transport 的請求計數驗證。
- NFR-170-03：變數解析失敗採 fail-open 至預設值（印 `ommd --resume <session-id>`），不得 fail-closed 或中斷退出。
- NFR-170-04：向後相容：本條新增輸出僅見於互動 session 結束行；依賴「結尾精確等於 `Goodbye!`」或逐行比對退出輸出的既有測試須同步更新（實作注意項，非放寬本 REQ 驗收）。

# 驗收條件（可測試）
- AC-170-01：以 pty 驅動互動 session（stdin 於提示符處關閉或輸入 `/exit`），擷取輸出最後數行：存在一行符合 `^ommd --resume [0-9a-f-]{36}$`，且該 UUID 對應 session store 內檔案 `<uuid>.json` 存在。
- AC-170-02：設 `CLAUDE_CODE_RESUME_HINT_COMMAND=mytool` 再啟動互動 session 並退出：hint 行為 `mytool --resume <uuid>`，且輸出不含 `ommd --resume`。
- AC-170-03：分別設 `CLAUDE_CODE_RESUME_HINT_COMMAND` 為 `my tool`、`my;rm`、`-tool`、`a/b`、`''`：五案皆印 `ommd --resume <uuid>`，退出碼與未設變數時一致，無錯誤訊息。
- AC-170-04：user 與 project（或 managed）至少兩層 settings（`env` 區塊設 `CLAUDE_CODE_RESUME_HINT_COMMAND=mytool`）且行程環境不設，退出後 hint 為 `ommd --resume <uuid>`（settings env 被忽略；managed 層同樣適用）。
- AC-170-05：`ommd -p "hi"` 正常結束，stdout 不出現 `--resume` 字樣。
- AC-170-06：`ommd --no-session-persistence` 互動 session 退出，輸出不出現 `--resume` 字樣。
- AC-170-07：以 mock transport 計數 API 請求：加入 hint 後總請求數與無 hint 實作一致（零新增請求）。
- AC-170-08：hint 行不含 ANSI 轉義序列（正規表達式檢查 `\x1b\[` 無匹配）。
- AC-170-09：stdout 寫入失敗（如 `ommd ... >&-`）時行程不 panic，退出碼與未印 hint 時一致。

# 開放問題（待確認，不自行決定）
- OQ-1：stdout 非 TTY（管線／重導向）時是否仍印 hint？✅ **已裁決（2026-12-05 PM，暫定工作假設）**：照印（與 `Goodbye!` 行為一致）；若實作後發現與 CC 實機不符，走變更控制修訂。見「裁決紀錄」。
- OQ-2：是否一併印 `--continue` 形式的 hint（如 `ommd --continue`）？✅ **已裁決（2026-12-05 PM，暫定工作假設）**：不印，僅 `--resume <id>`（FR-170-01／FR-170-02 維持）。
- OQ-3：wrapper 名稱驗證通過後，是否允許額外固定參數（如 `mytool resume <id>`）？✅ **已裁決（2026-12-05 PM，暫定工作假設）**：不擴張；語意為「名稱 + `--resume <session-id>`」。
- OQ-4：hint 是否應附帶 session name（若已設 `--name`）作為次要資訊？✅ **已裁決（2026-12-05 PM，暫定工作假設）**：不附帶；FR-170-09 白名單（wrapper 指令名＋`--resume`＋session id）。
- OQ-5：hint 與既有 `Goodbye!` 的確切相對順序是否需與 CC 逐字一致？✅ **已裁決（2026-12-05 PM，暫定工作假設）**：順序固定＝先 `Goodbye!`（若有）後 hint（FR-170-11）；hint 為最後一行；不要求與 CC 逐字一致（CC 未公開版面）。

# 相依
- REQ-010-session-resume.md（hint 指向 `--resume`；session id 與 store 格式來源。SA-010 現為 Redo，hint 的實作不阻塞 REQ 核可，但實作派工須以 SA-010 落地為前置）
- REQ-011-config-layers.md（settings `env` 區塊判定，FR-170-07）
- REQ-012-non-interactive.md（`-p` 排除範圍）
- REQ-154-interactive-rendering.md（互動退出路徑與輸出通道）

# 相關但不在本 REQ 範圍
- `CLAUDE_CODE_DISABLE_TERMINAL_TITLE`（CC 2.1.337 修復：終端標題模型請求停用）— ommd 終端標題為 session name 直設、無模型請求，另案評估，不在本 REQ。
- `--continue` 的 hint 形式、`--bg`／background session 的 hint 行為（CC 未載明）。
- `claude agents` 清單、resume picker 的 UI 調整（屬 REQ-010 範疇）。

# 建議里程碑
**M3（PM 已於 2026-12-05 裁決：M3，不插 M2 佇列；M2 現行佇列 SA-163→SA-168；前置＝SA-010 Redo 落地＋Lead 排程，未滿足不得派工；可與 SA-169 等小型 REQ 合批；「無技術阻塞」不構成插隊理由）。見「裁決紀錄」。**

# 裁決紀錄
**2026-12-05 PM 裁決（handoff/SA-170-pm-ruling.md）：里程碑 M3；OQ-1～OQ-5 採 SA 傾向為暫定工作假設（非最終裁決，實作前可帶新證據再提裁決）；登錄 backlog（SA-170，Source=sa，Pending，Medium，Owner=lead）。**
- M3 裁決：M2 佇列不插（SA-154 已部署並驗收 Done → SA-163 → SA-168）；依賴 REQ-010（SA-010 Redo 尚未交付）、REQ-011（已交付）、REQ-012（已驗收）、REQ-154（已驗收）。排程前置：SA-010 Redo 落地後由 Lead 於 M3 安排；本 REQ 為小型 parity 項，可與 SA-169 或其他小型 parity REQ 合批派工。
- OQ-1：stdout 非 TTY 照印（與 `Goodbye!` 一致）；若實作後與 CC 實機不符，走變更控制修訂。
- OQ-2：不印 `--continue` 形式 hint。
- OQ-3：不允許額外固定參數；維持「`<name> --resume <session-id>`」語意。
- OQ-4：不附帶 session name；FR-170-09 白名單僅 wrapper 指令名＋`--resume`＋session id。
- OQ-5：順序固定＝先 `Goodbye!`（若有）後 hint；hint 為最後一行，早於任何後續 process 輸出。
- 紅線（PM 重申）：`-p` 不印 hint；settings `env` 區塊之 `CLAUDE_CODE_RESUME_HINT_COMMAND` 一律忽略；純字串格式化零 I/O／零請求（mock transport 計數須與無 hint 實作一致）；變數不符 `^\w[\w-]*$` 整體忽略且 fail-open；`--no-session-persistence`／無 session id 不印；輸出白名單不含憑證／token／transcript；hint 不改變退出碼、stdout 寫入失敗不 panic；NFR-170-04：依賴「結尾精確等於 `Goodbye!`」之既有測試須同步更新。
- PM 預告驗收注意事項：AC-170-01 之 UUID 須對應 session store `<uuid>.json` 存在（pty 驅動驗證）；AC-170-09 以 `>&-` 驗證不 panic、退出碼不變；AC-170-04 須分別覆蓋 user／project／local／managed 至少兩層 settings env 被忽略。
- 登錄不構成派工。

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC 2.1.323 changelog 2026-11-12、env-vars 文件 2026-12-05 讀取）。
- 2026-12-05：PM 裁決（handoff/SA-170-pm-ruling.md）：里程碑 M3；OQ-1～OQ-5 暫定工作假設；OQ 區塊與建議里程碑改寫為裁決結果；新增「裁決紀錄」節。

## CC 2.1.358 實測（SA-170；sa 2027-01-01，PTY，`docs/architecture/SA-138/`）

輸出兩行：`Resume this session with:`、`claude --resume <id>`，結束碼 0。

| 情況 | 是否印 |
|---|---|
| `/exit`、`/quit`、裸 `exit`／`quit`、連按 Ctrl+C、連按 Ctrl+D、管線 stdin 後 `/exit` | 印 |
| 空會話（沒送過訊息）直接 `/exit` | **不印** |

- `CLAUDE_CODE_RESUME_HINT_COMMAND`：`mytool`、`my_tool-2` 採用；`my tool`、`my;rm`、`-tool`、`a/b`、空字串、`工具`、`mytöol` 回預設（只收 ASCII）；尾端換行會被去掉後採用（`abc\n` → `abc`）。
- 與 triage 暫定不同：空會話不印；尾端換行不是回預設。
- 未測：`--bg`、teleport、非 TTY stdout（stdout 不是終端時 CC 不進互動模式）。
