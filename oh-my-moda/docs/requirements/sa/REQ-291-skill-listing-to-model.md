# REQ-291：技能清單與 Skill 工具（模型自行選用技能）

**狀態：** PM 已採用（2026-12-22）。
**對應缺陷：** D-103

# 功能描述

讓模型知道有哪些技能，並能用 `Skill` 工具自行載入。涵蓋清單格式、frontmatter 與設定的效果、長度上限、呼叫結果與權限。
使用者輸入 `/名稱` 的行為不在本 REQ（見 REQ-003、REQ-007、REQ-027）。

# ommd 現況

結論：**模型完全無法自行使用技能**，不分內建、使用者、專案或外掛技能。

| 查核 | 結果 |
|---|---|
| 實跑 ommd 0.9.0-rc.4（隔離 HOME、本機 stub 端點，`--plugin-dir` 帶一個技能） | 請求的 `tools` 共 20 個，沒有 `Skill`；請求本文不含任何技能名稱或描述 |
| 原始碼 `crates/oh-my-moda-cli/src/tools.rs`、`interactive.rs` | 沒有登記 Skill 工具 |
| 原始碼 `crates/oh-my-moda-agent/src/core_system_prompt.rs` | 系統提示不含技能清單 |
| 原始碼 `slash_commands.rs` 的 `auto_load_skills` | 沒有任何呼叫端，設定路徑的技能不會在啟動時載入 |

# Claude Code 行為（來源）

依據：[官方] https://code.claude.com/docs/en/skills 、https://code.claude.com/docs/en/settings-reference （2026-12-22 讀取）；[實測] CC 2.1.355，隔離設定目錄、本機 stub 端點，`-p` 模式。

| # | 行為 | 依據 |
|---|---|---|
| S1 | 工具清單含 `Skill`，參數為 `skill`（必填字串）與 `args`（選填字串）。技能清單**不在**工具描述內，而是對話中的一段系統文字 | 實測 |
| S2 | 清單首行 `The following skills are available for use with the Skill tool:`，空一行後每個技能一列 `- <名稱>: <描述>` | 實測 |
| S3 | 內建、使用者、專案、`.claude/commands/` 自訂命令、外掛技能同列一份清單。順序為使用者、專案、自訂命令、外掛、內建 | 實測 |
| S4 | 外掛技能名稱為 `<外掛>:<技能>` | 官方、實測 |
| S5 | 名稱取目錄名；frontmatter `name` 不同時列為 `目錄名 (name)`，兩個名稱都能呼叫 | 實測 |
| S6 | `when_to_use` 接在描述後，格式 `<描述> - <when_to_use>`；沒有 `description` 時用內文第一個非空行 | 官方（附加、第一個非空行）、實測（分隔字元） |
| S7 | `disable-model-invocation: true` 不列入清單；`user-invocable: false` 照列 | 官方、實測 |
| S8 | 描述與 `when_to_use` 合計上限 1,536 字元，截斷後以 `…` 結尾（含在 1,536 內）；可用 `skillListingMaxDescChars` 調整 | 官方、實測 |
| S9 | 整份清單的預算為 context window 的 1%（`skillListingBudgetFraction`，預設 `0.01`），或以環境變數 `SLASH_COMMAND_TOOL_CHAR_BUDGET` 指定固定字元數。超出時保留所有名稱，從最少使用的技能開始拿掉描述 | 官方 |
| S10 | 預算實測：200K 模型為 8,000 字元、Opus 5.6 為 30,000 字元。超出時內建技能的描述全數保留，其他技能只列 `- <名稱>`；除錯記錄有一行 `Skill listing over budget` 警告 | 實測；換算公式官方未載明 |
| S11 | `skillOverrides`：`on` 列名稱與描述、`name-only` 只列名稱、`user-invocable-only` 與 `off` 不列。市集安裝的外掛技能不受影響；實測 `--plugin-dir` 外掛技能也不受影響 | 官方、實測 |
| S12 | 描述中的 `<`、`>` 轉為 `&lt;`、`&gt;`，並移除控制字元 | 官方、實測（角括號） |
| S13 | deny 規則 `Skill`：工具與清單都消失。deny 規則 `Skill(名稱)`：仍列在清單，呼叫時被擋。`--tools` 未含 `Skill` 時，工具與清單都不出現 | 實測 |
| S14 | subagent（general-purpose）的請求同樣含 `Skill` 工具與清單 | 實測 |
| S15 | 同名優先序：企業 > 使用者 > 專案 > 內建；技能優先於同名自訂命令；外掛技能有前綴，不與其他來源衝突。實測使用者與專案同名時清單只列一筆 | 官方、實測 |

呼叫結果（實測）：

| 情境 | `tool_result` |
|---|---|
| 成功 | `Launching skill: <名稱>`；接著一則 user 文字：`Base directory for this skill: <技能目錄>`、空行、展開參數後的 SKILL.md 內文 |
| 同一技能、內容相同，再次呼叫 | `Launching skill: <名稱>`；接著 `Skill /<名稱> is already loaded above; instructions unchanged.`，有參數時後接 ` Arguments: <args>` |
| `disable-model-invocation` | 錯誤：`Skill <名稱> cannot be used with Skill tool due to disable-model-invocation. Ask the user to run /<名稱> themselves — it cannot be invoked via the Skill tool. Do not replicate this skill's workflow by other means — it is reserved for explicit user invocation.` |
| `skillOverrides` 為 `off` 或 `user-invocable-only` | 錯誤：`Skill <名稱> is disabled for model invocation in skillOverrides settings` |
| 不存在 | 錯誤：`Unknown skill: <名稱>` |
| 內建 CLI 命令（例：compact） | 錯誤：`compact is a built-in CLI command, not a skill. Ask the user to run /compact themselves — it cannot be invoked via the Skill tool.` |
| deny 規則 `Skill(名稱)` | 錯誤：`Skill execution blocked by permission rules` |
| 技能宣告 `allowed-tools`、`-p` 預設權限模式、無 allow 規則 | 錯誤：`Execute skill: <名稱>. The user can add the allow rule Skill(<名稱>) to .claude/settings.local.json to let it run without asking.` |

另外實測：名稱前多一個 `/` 可接受；外掛技能省略前綴也能呼叫；未宣告 `allowed-tools` 的技能在預設權限模式下不需核准。

未測：互動模式的核准畫面、多回合後清單變動時的重送方式、壓縮後的清單內容。

# 使用者故事

作為開發者，我希望描述工作後，ommd 的模型能自行找到並套用我或外掛提供的技能，不必記住每個技能名稱。

# 功能需求（FR）

## A. 清單

- **FR-291-01 提供清單**：有可用技能且 `Skill` 工具可用時，送模型的請求必須含一份技能清單，格式依 S2。互動模式與 `-p` 相同。
  - 清單不放在 `Skill` 工具描述內。
  - 放在系統提示或對話中的系統文字皆可（ommd 自訂：moda 端點未必接受對話中的 `system` 角色）。同一份請求只能出現一次有效清單。
- **FR-291-02 來源**：內建技能、使用者技能、專案技能、自訂命令、外掛技能（含 `--plugin-dir`、`--plugin-url`）列在同一份清單，順序依 S3。啟動時必須載入這些來源；某個技能檔損壞時略過該技能，不影響其他技能。
- **FR-291-03 名稱**：依 S4、S5；同名依 S15 只列一筆。
- **FR-291-04 描述**：依 S6、S8、S12。
- **FR-291-05 frontmatter**：依 S7。
- **FR-291-06 `skillOverrides`**：依 S11，設定檔各層皆可設定；未列的技能視為 `on`。
- **FR-291-07 單筆上限**：`skillListingMaxDescChars`，正整數，預設 1536。
- **FR-291-08 總量上限**：
  - 優先序：環境變數 `SLASH_COMMAND_TOOL_CHAR_BUDGET` → `skillListingBudgetFraction`（大於 0、至多 1，預設 0.01）。
  - 字元數＝context window（token）× 比例 × 4（ommd 自訂；與 S10 的 200K 模型實測相符）。context window 未知時用 8,000 字元（ommd 自訂）。
  - 超出時所有名稱都保留；先保留內建技能的描述，其餘技能依使用次數由多到少放入描述，放不下的只列名稱。沒有使用紀錄時依清單順序（ommd 自訂）。
  - 超出時在除錯記錄寫一行警告，含技能數、實際字元數與預算；不印到 stdout。
- **FR-291-09 無清單的情況**：沒有可用技能、`Skill` 被 deny、`--tools` 未含 `Skill`、`--disable-slash-commands`（REQ-027 FR-027-03）時，不送清單。

## B. Skill 工具

- **FR-291-10 工具定義**：名稱 `Skill`，參數依 S1。描述須說明：先看清單、只能用清單上的名稱或使用者輸入的名稱、技能載入後照其指示做。
- **FR-291-11 成功**：回傳與後續 user 文字依「呼叫結果」表。
  - 參數展開：`$ARGUMENTS`、`$ARGUMENTS[N]`、`$N`；內文沒有占位符而有參數時，在末尾附加 `ARGUMENTS: <args>`（官方）。
  - 名稱接受目錄名、frontmatter `name`、`外掛:技能`、省略外掛前綴（僅在不重複時；ommd 自訂），以及開頭多一個 `/`。
- **FR-291-12 重複呼叫**：展開後內容與對話中既有的一份相同時，只送「already loaded」提示；內容不同則重送全文。
- **FR-291-13 錯誤**：文字依「呼叫結果」表，`is_error` 為 true，工作階段繼續。
- **FR-291-14 權限**：
  - 支援 `Skill`、`Skill(名稱)`、`Skill(名稱 *)` 的 allow／ask／deny。
  - 技能未宣告 `allowed-tools` 時預設放行；有宣告時依權限模式要求核准，`-p` 無法詢問時回錯誤。
- **FR-291-15 不自動執行腳本**：ommd 技能目錄若有 `script`／`run.sh`，`Skill` 工具只回傳 SKILL.md 內文，不執行該腳本（ommd 自訂）。模型要執行時經 Bash 工具，受 Bash 權限規則管制。
- **FR-291-16 subagent**：subagent 的工具含 `Skill` 時，其請求同樣含清單。

# 非功能需求

- NFR-291-01：同一工作階段中技能未變動時，清單文字必須逐位元相同，以免破壞提示快取。
- NFR-291-02：技能描述屬外部文字，必須先依 S12 處理再放入請求。
- NFR-291-03：清單只含名稱與描述，不得含 SKILL.md 其餘內文或檔案絕對路徑。

# 驗收條件（AC）

全部以本機 stub 端點擷取請求驗證，使用隔離 HOME。

- AC-291-01：使用者、專案、自訂命令、`--plugin-dir` 外掛各一個技能，執行 `ommd -p hi` → 請求 `tools` 含 `Skill`；清單首行符合 S2；四個技能各一列，外掛技能為 `外掛:技能`；清單只出現一次。
- AC-291-02：互動模式送出一則訊息 → 清單內容與 AC-291-01 相同。
- AC-291-03：`disable-model-invocation: true` 的技能不在清單；`user-invocable: false` 的技能在清單。
- AC-291-04：`description: A`、`when_to_use: B` → 該列為 `- 名稱: A - B`；沒有 `description` → 顯示內文第一個非空行。
- AC-291-05：描述 3,000 字元 → 該列描述恰為 1,536 字元且以 `…` 結尾；`skillListingMaxDescChars: 100` → 恰為 100 字元。
- AC-291-06：60 個各 900 字元描述的技能、200K 模型 → 60 個名稱都在；至少一列只有名稱；內建技能描述都保留；除錯記錄有警告；stdout 無警告。
- AC-291-07：`SLASH_COMMAND_TOOL_CHAR_BUDGET=5000` → 有描述的技能數少於 AC-291-06。
- AC-291-08：`skillOverrides` 分別設 `name-only`、`user-invocable-only`、`off` → 只列名稱、不列、不列；對後兩者呼叫 `Skill` 回傳對應錯誤。
- AC-291-09：描述含 `<branch>` → 清單顯示 `&lt;branch&gt;`。
- AC-291-10：stub 回傳 `Skill` 呼叫（`args: "A1 B2"`，內文含 `$ARGUMENTS`）→ 下一個請求含 `Launching skill: 名稱`、技能目錄與展開後的 `A1 B2`；內文無占位符時末尾為 `ARGUMENTS: A1 B2`。
- AC-291-11：同一呼叫重複兩次 → 第二次只有 `already loaded` 提示，內文不重複。
- AC-291-12：不存在的名稱、`compact`、`disable-model-invocation` 技能 → 各回傳表列錯誤，`is_error` 為 true，之後仍能完成該輪。
- AC-291-13：deny `Skill` → `tools` 無 `Skill` 且無清單；deny `Skill(名稱)` → 仍在清單，呼叫回傳 `Skill execution blocked by permission rules`；`--tools Bash,Read` → 無 `Skill`、無清單。
- AC-291-14：技能宣告 `allowed-tools`，`-p` 預設模式無 allow 規則 → 呼叫回傳需核准的錯誤；加 `--allowedTools "Skill(名稱)"` → 成功。
- AC-291-15：技能目錄含會建立標記檔的 `run.sh` → 模型呼叫 `Skill` 後標記檔不存在。
- AC-291-16：使用者與專案有同名技能 → 清單一筆，描述為使用者版本；專案技能與自訂命令同名 → 清單一筆，描述為技能版本；外掛有同名技能 → 另列一筆 `外掛:名稱`。
- AC-291-16b（D-396；sa 2027-01-01，CC 2.1.358 實測，`docs/architecture/D-396/`）：外掛 `alpha`、`beta` 各有技能 `dup` → 清單兩筆 `alpha:dup`、`beta:dup`；`Skill` 工具與 `/alpha:dup`、`/beta:dup` 各載入自己的內容。`Skill` 工具給裸名 `dup` → 錯誤 `Unknown skill: dup. Several skills match that name: alpha:dup, beta:dup — invoke one by its full name.`。使用者打 `/dup` → 載入 `--plugin-dir` 順序在前者。
  - ommd 部署版現況（`ommd.txt`）：第二個被略過（`plugin "beta": skill 'dup' is already loaded, skipped`），`beta:dup` 用不了；`Skill` 裸名載入第一個（不符）。另 `--plugin-dir` 不可重複給（CC 可以）。
- AC-291-16c（D-396 補測；CC 2.1.358，`-p`，`docs/architecture/D-396/cc2-2.1.358.txt`）：
  - `--plugin-dir` 順序反轉 → 歧義訊息名稱序跟著反轉（`beta:dup, alpha:dup`）。
  - 使用者輸入 `/dup`、`/alpha:dup` **不受** `Skill(…)` deny 限制，照常載入（`Skill` 工具受限）。ommd 同樣不擋，不需另登缺陷。
  - 第二個技能 `disable-model-invocation: true` → `Skill("dup")` 不算歧義、載第一個；第一個才有該鍵 → 回該鍵的錯誤，不改載第二個。
  - 子代理 `skills: [dup]` → 預載第一個（不因歧義略過）。
  - 使用者技能 `dup` 與兩外掛並存 → `/dup`、`Skill("dup")` 都取使用者技能。
  - 第一個 `user-invocable: false` → `/dup` 回 `This skill can only be invoked by Claude, not directly by users. …`；只有第二個有該鍵 → 載第一個。
  - `PreToolUse` 的 `tool_input.skill` 是模型給的原字串（`dup` 或 `alpha:dup`），不改成全名。
  - `--bare`：`/beta:dup` 載 beta、`/dup` 載第一個。
- AC-291-17：一個 SKILL.md 的 frontmatter 損壞 → 其他技能照列，exit 0。
- AC-291-18：`Agent` 工具啟動的 subagent 請求含 `Skill` 與清單。
- AC-291-19：連續兩輪、技能未變 → 兩次請求的清單文字逐位元相同。

# 相依

- REQ-007（技能）、REQ-027（停用技能）、REQ-063（外掛）、REQ-165（受管鎖定來源）
- D-101（`-p` 載入 `--plugin-dir`）

# 不在本 REQ 範圍

- 技能背景執行與 `background` frontmatter：REQ-151。
- MCP 提供的技能：REQ-111。
- `/reload-skills`：REQ-281。
- `context: fork`（在 subagent 執行技能）、`paths`、`model`、`effort`、內文的動態命令、`/skills` 選單、`allowed-tools` 的暫時授權效果。未支援前，含這些欄位的技能照常列出並載入內文。

# 建議里程碑

v0.11.0（v0.10.0 已切分支）。可拆兩單：A（清單與來源載入）與 B（Skill 工具），須同版出貨；只有清單而沒有工具時模型無法呼叫。

# ommd 自訂值（PM 已於 2026-12-22 全部核准）

1. 清單放在系統提示或系統文字皆可（FR-291-01）。
2. 預算換算 ×4、未知 context window 用 8,000 字元、無使用紀錄時依清單順序（FR-291-08）。
3. 省略外掛前綴僅在不重複時接受（FR-291-11）。
4. `Skill` 工具不執行 `run.sh`（FR-291-15）。

嚴重度：High（PM 2026-12-22 由 Medium 調整）。理由：實測確認模型完全無法使用技能，且影響所有來源。

# 變更紀錄

- 2026-12-22 初版（SA，D-103）。
- 2026-12-22 PM 採用：狀態、自訂值、嚴重度與里程碑更新；FR／AC 未變更。
