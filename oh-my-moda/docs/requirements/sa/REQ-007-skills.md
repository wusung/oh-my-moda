# 功能描述
skills 系統允許用戶定義和載入可重用的代理腳本或命令序列，以簡化複雜操作並擴充 Claude Code 的功能。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的說明中提到 skills，以及官方文件的 skill 系統描述，Claude Code 支援透過 `/skill` 命令載入和執行預定義的 skill 腳本。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個經常執行特定序列操作的開發者，我想要能夠定義一次性的 skill 腳本來封裝這些操作，這樣我就可以透過簡單的命令調用它們，而不需要每次都記住和輸入完整的步驟。

# 功能需求 (FR)
FR-007-01: 系統必須接受 `/skill` 斜線命令來載入和執行 skill 腳本
FR-007-02: 系統必須提供機制來定義和儲存 skill 腳本
FR-007-03: 系統必須允許 skill 腳本接受參數並產生結果
FR-007-04: 系統必須適當處理 skill 執行錯誤並提供有意義的錯誤訊息

## 一則訊息疊加多個技能（SA-424；sa 2026-12-31）

依據：https://code.claude.com/docs/en/skills#stack-several-skills-in-one-message 。實測 CC 2.1.358（TUI 與 `-p`，loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-424/out/cc.txt`。ommd 現況：只處理開頭一個 `/<名>`（`crates/oh-my-moda-agent/src/slash_commands/top_level_skill.rs:37`）。

| 輸入（互動） | 展開 | 每個技能的 `$ARGUMENTS` |
|---|---|---|
| `/s1 /s2 123` | s1、s2 | `123` |
| `/s1 … /s7 z` | s1～s6（第一個加最多 5 個） | `/s7 z` |
| `/s1 /nosuch /s2 x` | s1 | `/nosuch /s2 x` |
| 中間是 `context: fork`、`user-invocable: false` 技能或內建命令 | 到前一個為止 | 該 token 起的全部 |
| `/s1 word /s2` | s1 | `word /s2` |
| `/s1 /s1 q` | s1 兩次 | `q` |
| `/s1 /s2`＋換行＋`more` | s1、s2 | `more` |
| `/fk /s1 x`（第一個是 fork 技能） | fk | `/s1 x` |

- FR-007-STACK-01：互動輸入開頭連續的 `/<名>` 依上表展開，依出現順序各成一段（各帶名稱與引數）；第一個之後只接受可由使用者叫用、非 fork 的技能，最多再 5 個。
- FR-007-STACK-02：沒有 `$ARGUMENTS` 佔位的技能，引數照既有規則附在其後（`ARGUMENTS: <引數>`）。
- FR-007-STACK-03：`-p`／SDK 只載入第一個技能，其餘整串為引數。
- FR-007-STACK-04：`/loop` 這類引數以另一個命令開頭的技能，展開在它之前停止〔文，未實測〕。
- AC-007-STACK-01：上表各列以假端點核對送出的技能段落、順序與引數。
- AC-007-STACK-02：同一行 `/s1 /s2 123`，互動送出兩段、`-p` 只送 s1 且引數為 `/s2 123`。
- 待決：疊加的各技能 `allowed-tools`／`model` 等 frontmatter 如何合併，CC 未實測；預設：`allowed-tools` 聯集，`model`／`effort` 取第一個。
- **PM 裁決（2026-12-31，取代上列預設的 `allowed-tools` 部分）：** 疊加後的權限不得比任一技能單獨執行時更寬。免詢問只適用於每個疊加技能的 `allowed-tools` 都涵蓋的呼叫（交集，未列視為空）；`disallowed-tools` 取聯集；`model`／`effort` 取第一個。sa 補測 CC，若不同再裁。
- **PM 重裁（2027-01-01，取代上一條的交集）：** 照 CC，`allowed-tools` 取聯集。理由：每個技能本來就能自行宣告任意 `allowed-tools`，且只有使用者明確打出的技能會疊加，交集擋不到額外風險。`disallowed-tools`、`model`／`effort` 不變；專案技能的信任要求照舊。
- **PM 裁決（2027-01-01，SA-424 範圍）：** 本項的聯集只及於技能內嵌命令（ommd 現行唯一的 `allowed-tools` 作用點）；未受信任的專案技能規則不得併入。回合內的暫時授權、`disallowed-tools`、`model`、`effort` 另立 SA-434。
  - **sa 補測（CC 2.1.358，互動、`--permission-mode default`）：CC 是聯集，與本裁決（交集）不同，待 PM 再裁。** 技能 `at` 只列 `Bash(touch:*)`、`mk` 只列 `Bash(mkdir:*)`、`none` 未列。`/at /none`、`/none /at` 的 `touch` 免詢問；`/at /mk`、`/mk /at` 的 `touch` 與 `mkdir` 都免詢問。對照：無技能、`/none`、`/mk`（跑 `touch`）都詢問。輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-424/out/cc-allowed.txt`（探針 `probe-allowed.py`）。

# 非功能需求
NFR-007-01: skill 載入和執行不應該顯著增加延遲
NFR-007-02: 系統應該提供清晰的文檔說明如何創建和使用 skills
NFR-007-03: skill 腳本應該在沙盒環境中執行以確保安全
NFR-007-04: 系統應該支援社區共享的 skill 庫

# 驗收條件（可測試）
AC-007-01: 定義一個簡單的 skill 後，使用 `/skill <skill_name>` 應該成功執行該 skill
AC-007-02: skill 腳本應該能夠接受命令列參數
AC-007-03: 當 skill 腳本拋出異常時，系統應該顯示錯誤但不崩潰
AC-007-04: 系統應該提供列出已安裝 skills 的方式

# 相依
- 外掛程式腳本執行環境（必須能夠安全地執行 skill 腳本）
- 套件管理或檔案存取系統（必須能夠載入 skill 腳本）
- 命令解析系統（必須能夠識別和處理 `/skill` 命令）
- 參數傳遞系統（必須能夠將參數傳遞給 skill 腳本）

# 建議里程碑
M2 - 這是一個擴充功能，建議在核心功能穩定後添加

# 相關
- 技能如何列給模型、`Skill` 工具：REQ-291-skill-listing-to-model.md（D-103）。

# 開放問題
- skill 腳本應該使用什麼語法或格式？
- 是否應該允許 skills 相互依賴？
- 應該如何處理 skill 的版本控制和更新？
- 是否應該提供官方的 skill 庫或市場？

> 2026-12-31（sa）：新增 SA-424 多技能疊加段落。

## 附腳本的技能不直接執行（PM 裁決 2027-01-01，D-413）

- 使用者輸入 `/<名稱>` 只載入技能內文，照 CC；**不直接執行** `run.sh` 或指定的 `script`。適用所有叫用路徑（互動、`-p`、`Skill` 工具、外掛、`skills.paths`）。
- 要跑腳本時，由模型以 `Bash` 執行，或技能內文用內嵌命令（`!`）；兩者都受權限、沙箱與 managed 限制。
- 本節取代 FR-007-01～03、AC-007-02 中「直接執行腳本並傳參數」的語意。理由：直接執行繞過全部安全控制，且 `skills.paths` 可由專案設定指定。
- 行為變更：寫入 changelog 與 `docs/usage.md`，附改寫方式（內嵌命令呼叫 `${CLAUDE_SKILL_DIR}/run.sh`，實作前確認變數可用）。

## frontmatter 布林值（CC 2.1.358 實測；sa 2027-01-01，`docs/architecture/REQ-143/`）

| 寫法（`disable-model-invocation`、`user-invocable` 相同） | 判定 |
|---|---|
| `true`／`yes`／`on`／`1`，不分大小寫（`tRue`、`yEs`）、帶引號（`"yes"`、`" true "`）、行尾註解 | 真 |
| `false`／`no`／`off`／`0`（同上各寫法） | 假 |
| `maybe`、`y`、`n`、`2`、`[true]`、空值、`null`、`~` | **非真** |

- 只有「欄位不存在」套預設值。欄位存在但非真時：`disable-model-invocation` 視為 `false`（模型可呼叫）；**`user-invocable` 視為 `false`（使用者不可呼叫，`/名稱` 回「This skill can only be invoked by Claude…」）**，空值亦同。
- CC 對無法辨識的值沒有警告。
- **需求：** ommd 照此解析兩欄位。triage SA-152 附帶缺陷草案「空值維持預設」對 `user-invocable` 與 CC 不符。
- AC-007-BOOL-01：`disable-model-invocation: yes` → 模型呼叫被拒且不在清單；只改 `no` → 可呼叫。
- AC-007-BOOL-02：`user-invocable:`（空值）→ `/名稱` 被拒；刪掉該行 → 可執行。

## CC 2.1.358 實測：空內文與未知 frontmatter 欄位 （sa 2027-01-01，`docs/architecture/SA-3SHORT/`，bwrap 斷網、假 HOME 與假 managed 檔）

| `SKILL.md` | 清單 | 呼叫（`Skill` 工具與 `/名稱` 相同） |
|---|---|---|
| 0 bytes | 列出，描述「Skill」 | 載入，只有「Base directory for this skill: …」 |
| 只有 frontmatter、內文只有空白 | 列出（用 description） | 同上，內文空 |
| 無 frontmatter | 描述取首行 | 載入內文 |
| 未知欄位（含巢狀、`Allowed_Tools`） | 列出 | 忽略欄位，內文照常 |
| frontmatter YAML 壞掉（未閉合 `[`） | 列出，description 仍讀到 | 內文照常 |

皆不報錯、exit 0。

**PM 裁決（2027-01-01）：照 CC。** 上列情形 ommd 照常列出與載入、不報錯。
