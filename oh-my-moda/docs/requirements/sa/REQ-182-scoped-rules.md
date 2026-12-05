# 功能說明

ommd 目前沒有 `.claude/rules/` 機制：`crates/oh-my-moda-agent/src/claude_md.rs` 只實作 5 層 CLAUDE.md／CLAUDE.local.md 的啟動時一次注入（user → project ×2 → local ×2），無 rules 目錄發現、無 frontmatter 解析、無按需（path-scoped）載入。大型 repo 因此只能把所有指令塞進單一 CLAUDE.md，或依賴人工紀律遵守——與 Claude Code 行為不一致。本 REQ 規格化 `.claude/rules/` 的發現、啟動載入、path-scoped 按需載入、frontmatter 與 glob 語意、symlink／排除設定。

# Claude Code 行為（來源）

來源：https://code.claude.com/docs/en/memory（2026-12-05 讀取，`## Organize rules with `.claude/rules/`` 節及相關子節）。要點（逐字語意）：

**目錄與發現**
- 規則檔放在 project 的 `.claude/rules/`；所有 `.md` 檔**遞迴**發現（可建 `frontend/`、`backend/` 子目錄）。
- User-level 規則放 `~/.claude/rules/`，套用到該機器上所有專案。
- 無 `paths` frontmatter 的規則：**啟動時載入**，優先級與 `.claude/CLAUDE.md` 相同。
- Project 規則在 `--setting-sources` 排除 `project` 時被跳過（v2.1.211 起；之前版本 path-scoped 與巢狀 rules 即使在 project 被排除時仍載入）。

**Path-scoped rules（`paths` frontmatter）**
- `paths` 以 YAML frontmatter 宣告：YAML list 或逗號分隔字串。`paths` 是規則檔中**唯一被讀取的欄位**，其他欄位靜默忽略；frontmatter 在載入前從內容移除。
- frontmatter 的 YAML 解析失敗 → 忽略 frontmatter、視為無 `paths` 的規則（啟動載入）；`claude --debug` 可見解析錯誤。
- path-scoped 規則在 **Claude 對匹配檔案使用 Read、Write、Edit 工具時**載入；也在 Claude 以「計入 read 的 Bash 命令」檢視單一檔案時載入（例：`cat`、`head`）。透過指向專案目錄的 symlink 路徑到達檔案時，匹配亦成立。
- 各 pattern 的 base directory：project 規則＝規則檔所在 `.claude` 資料夾的**父目錄**；user-level 規則＝會話主工作目錄。
- Glob 語法：`**/*.ts`（任意深度）、`src/**/*`（目錄下全部）、`*.md`（任意深度 `.md`）、`/*.md`（僅 base dir 頂層）、`src/components/*.tsx`（僅該層）；brace expansion `src/**/*.{ts,tsx}`、`lib/**/*.ts`、多組 brace 相乘（`{a,b}/{c,d}/*.{ts,tsx}` → 8 個）。`[` 視為 bracket expression 開頭；無法解析為 bracket 的 `[`（如 `photos [2024/**`）→ 該 pattern 不匹配任何檔案、其他 pattern 續用；要匹配字面 `[` 需單引號跳脫（`'photos \[2024/**'`）。
- 預算：單一規則的 `paths` 清單共用 **1,000 個展開後 pattern 與 4 MiB** 上限；無 brace 的 pattern 不佔預算；超限的 pattern 以未展開形式使用（其字面 brace 匹配不到任何檔案）。
- 若要讓 path-scoped 規則涵蓋 sibling git worktree，需在該 worktree 啟動 Claude Code（或用 `/cd` 移入）。
- `/compact` 之後 project-root CLAUDE.md 從磁碟重讀重注入；path-scoped 規則按需再次載入。

**載入順序**
- User-level 規則先載入，project 規則後載入；兩者不互相覆寫，衝突時可能遵循任一（文件明示 user 先、project 後，project 規則在 context 中位置較後）。
- 無 `paths` 的 project 規則與 `.claude/CLAUDE.md` 同優先級。

**Symlink**
- `.claude/rules/` 支援 symlink；循環 symlink 被偵測並優雅處理。
- symlink 目標在工作目錄外 → 視同 external import：**未經使用者批准不載入**；批准後僅無 `paths` 的規則載入（帶 `paths` 的外部規則不載入）。
- 指向網路路徑（`\\server\`、`/net`、`/Network`）的連結不跟隨；`\\wsl$` 不算網路路徑。

**排除**
- `claudeMdExcludes`（settings，任一層可設、陣列跨層合併）：以絕對路徑 glob 排除特定 CLAUDE.md／rules 檔；可排除 rules 目錄（例 `"/home/user/monorepo/other-team/.claude/rules/**"`）；不可排除 managed CLAUDE.md；symlink 規則以連結路徑或目標路徑任一匹配即排除（v2.1.239 前僅目標路徑）。

**可觀測性**
- `InstructionsLoaded` hook 記錄哪些 CLAUDE.md／rules 檔被載入、何時、為何（含 path-scoped 規則與巢狀子目錄 CLAUDE.md 的延遲載入）——用於除錯 path-specific 規則。
- `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` ＋ `--add-dir <dir>`：額外目錄的 `CLAUDE.md`／`.claude/CLAUDE.md`／`CLAUDE.local.md`／`.claude/rules/*.md` 會載入，但**帶 `paths` 的規則除外**。
- `claude --debug` 可見 frontmatter 解析錯誤。

# 使用者故事

作為在大型 repo（或 monorepo）工作的開發者，我希望把專案指令拆成 `.claude/rules/*.md` 按主題分檔，且與路徑無關的規則在啟動時自動帶入、與路徑相關的規則（如 `src/api/**` 才適用 API 規範）只在我實際讀寫匹配檔案時才注入 context——不必把全部指令塞進一個巨大的 CLAUDE.md，也不必每次手動提醒模型。

# 功能需求 (FR)

- FR-182-01: **Project 規則發現**：會話啟動時自 `<root>/.claude/rules/`（`<root>`＝最近含 `.git` 之祖先，reuse `claude_md.rs::find_project_root`）遞迴掃描所有副檔名為 `.md` 的檔案（含子目錄）。單一規則檔讀取失敗（不可讀／非 UTF-8）→ 一行警告（不含內容）、其餘檔案照常載入。
- FR-182-02: **User 規則發現**：`<home>/.claude/rules/` 遞迴掃描 `.md`，規則同上。User 規則先於 project 規則載入（FR-182-03 注入順序）。
- FR-182-03: **啟動注入（無 `paths` 規則）**：無 `paths` frontmatter 的規則於會話建立時注入（含互動、`-p`、`--resume`／`--continue`；時機與 REQ-008 FR-008-07 相同）。注入順序：user 層（路徑字典序）→ project 層（路徑字典序）；整體區塊接在 `.claude/CLAUDE.md`（local 層）之後、auto-memory 之前。每個檔案以標記包覆（`<!-- user rule: <絕對路徑> --> … <!-- /user rule -->`／`<!-- project rule: <絕對路徑> --> … <!-- /project rule -->`）。同檔案每會話最多注入一次。
- FR-182-04: **Path-scoped 規則按需注入**：帶 `paths` 的規則不於啟動注入。當本會話中 Read／Write／Edit 工具操作的目標路徑（絕對化後）匹配任一 pattern，或 Bash 工具執行的命令被判定為「讀取單一檔案」且該檔路徑匹配，該規則檔全文注入當前上下文（一次）。「計入 read 的 Bash 命令」的判定範圍見 OQ-2。
- FR-182-05: **Glob 語意**：支援 `**`（任意層級）、`*`（單層）、`?`；bracket 表達 `[abc]`／`[a-z]`；brace expansion `{a,b}`（可巢狀、多組相乘，展開後總數計入預算）；`**/` 前綴可匹配頂層；pattern 以規則 base dir 為基準（project 規則＝`.claude` 的父目錄；user 規則＝會話主工作目錄）；`[` 無法解析為 bracket 時該 pattern 不匹配任何檔案、同規則其他 pattern 照常生效；pattern 內以 `\[`（單引號內）表示字面 `[`。匹配對絕對路徑進行，pattern 相對 base dir。
- FR-182-06: **預算**：單一規則檔的 `paths` 清單共用 1,000 個展開後 pattern 與 4 MiB（估算位元組）預算；無 brace 的 pattern 不佔預算；某 pattern 展開後超出預算 → 該 pattern 以未展開形式嘗試匹配（CC 語意），並於 debug 記錄一行；其餘 pattern 不受影響。
- FR-182-07: **Frontmatter 解析**：僅 `paths` 欄位生效，其餘欄位靜默忽略；`paths` 接受 YAML list 或逗號分隔字串；YAML 語法錯誤 → 整個 frontmatter 忽略、規則視為無 `paths`（啟動注入）＋ `--debug` 記錄一行解析錯誤；frontmatter 區塊載入前從內容移除。
- FR-182-08: **Symlink**：規則檔／目錄為 symlink 時照常載入；循環 symlink 以已訪問路徑集合偵測並跳過（debug 一行）。Target 在工作目錄外 → 未經使用者批准不載入（debug 記錄 `skipped (external, not approved)`）；批准後僅無 `paths` 規則載入；網路路徑（UNC `\\`、`/net/`、`/Network/`）一律不跟隨。批准機制見 OQ-5。
- FR-182-09: **`--setting-sources`**：`project` 被排除時，project 規則完全不載入（啟動與按需皆然），user 規則不受影響。
- FR-182-10: **`claudeMdExcludes`**：新增此 settings 鍵（任一層可設、陣列跨層合併、絕對路徑 glob）。匹配到的 rules 檔（以連結路徑或目標路徑任一匹配）不載入、不警告；managed 層 CLAUDE.md 不可排除（規則不適用 managed 規則本身以外的檔案類型）。`--add-dir` ＋ `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`：額外目錄的 `.claude/rules/*.md` 載入，但帶 `paths` 者不載入（對齊 CC）。
- FR-182-11: **去重與 compact**：每會話每規則檔僅注入一次（啟動批次＋按需觸發合併計數）；`/compact`（或 REQ-009 等價機制）後，path-scoped 規則的「已注入」標記重置，可於後續回合再次按需注入；無 `paths` 規則的啟動注入語意不變。
- FR-182-12: **診斷**：`--debug` 對每個規則檔輸出一行：`rule loaded (launch|on-demand:<觸發路徑>|excluded|unreadable|frontmatter-error|external-unapproved|symlink-loop)`；對齊 CC `InstructionsLoaded` 的資訊量（hook 本體不在本 REQ）。
- FR-182-13: **優先級**：注入順序 user（路徑字典序）→ project（路徑字典序）；同檔案以路徑為鍵去重；user 與 project 規則衝突時不偵測、不報錯（與 CC 一致）。

# 非功能需求

- NFR-182-01：path-scoped 匹配在每次 Read/Write/Edit／Bash 呼叫上額外增加 < 5ms（pattern 預編譯＋快取；每會話只編譯一次）。
- NFR-182-02：規則檔讀取為 UTF-8；非 UTF-8 或讀取錯誤 → 警告一行、跳過該檔、不影響其他規則、不中斷會話。
- NFR-182-03：規則內容不得寫入 log／telemetry／debug 檔（僅路徑與決策）；警告不含檔案內容。
- NFR-182-04：注入內容原樣（byte-for-byte，UTF-8），不截斷（除非另立上限，見 OQ-6）。
- NFR-182-05：glob 編譯不得有 ReDoS 風險（以 globset 等價庫或自實作線性時間匹配；禁止把未跳脫的 pattern 直接當 regex）。

# 驗收條件（可測試）

- AC-182-01：fixture：`<tmp>/proj/.claude/rules/a.md`（無 paths）＋ fresh `HOME=<tmp>/home` → `ommd -p "…"` 輸出含 a.md 內容（啟動注入），標記含絕對路徑。
- AC-182-02：`home/.claude/rules/u.md`（無 paths）＋ `proj/.claude/rules/p.md`（無 paths）→ 注入區塊中 user 規則區塊先於 project 規則區塊（以標記順序驗證）。
- AC-182-03：`proj/.claude/rules/api.md` 帶 `paths: ["src/api/**/*.ts"]` → 啟動注入**不含** api.md；對 `src/api/x.ts` 執行 Read → 該回合模型可見 api.md 內容（以 marker 字串驗證）；再次 Read 同檔不重複注入（注入計數=1，debug 可查）。
- AC-182-04：同一 api.md，Write 到 `src/api/y.ts` 亦觸發注入；對 `src/other/z.ts` 不觸發。
- AC-182-05：Bash 注入 `cat src/api/x.ts`（計入 read 的命令、單一檔案引數）→ 觸發；`cat a.ts b.ts`（多檔）→ 不觸發（pending OQ-2 裁決後定案）。
- AC-182-06：`paths: "src/**/*.{ts,tsx}"`（逗號分隔字串）與 YAML list 兩種寫法皆生效；`[` 不成對（`photos [2024/**`）→ 該 pattern 不匹配、同清單其他 pattern 正常。
- AC-182-07：brace 展開預算：構造 1,001 個 `{a,b}` 展開的 rule → 超出預算的 pattern 以未展開形式處理（不匹配含 brace 的字面名以外的檔案），不 panic、session 正常。
- AC-182-08：frontmatter 非法 YAML（`paths: [unclosed`）→ 規則視為無 `paths` 啟動注入；`--debug` 輸出解析錯誤一行。
- AC-182-09：`--setting-sources` 排除 `project` → project 規則（含按需）不載入；user 規則照常。
- AC-182-10：`claudeMdExcludes: ["<abs>/proj/.claude/rules/**"]` → 該目錄規則不注入；對 symlink 規則以連結路徑與目標路徑各測一次。
- AC-182-11：symlink 規則指向工作目錄外 → 不載入、debug 一行 `external-unapproved`；指向目錄內的 symlink → 正常載入；循環 symlink（a→b→a）→ 不掛起、debug 記錄。
- AC-182-12：`/compact` 後再次 Read 匹配檔案 → path-scoped 規則再次注入（去重重置）。
- AC-182-13：規則檔含非 UTF-8 → 警告一行、會話正常、該規則跳過。
- AC-182-14：`--add-dir <dir2>` ＋ `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` → dir2 無 `paths` 規則載入、dir2 有 `paths` 規則不載入。

# 開放問題（待 PM／Lead 裁決）

- OQ-1（PM）：User-level 規則的 base dir——CC 定義為「session 主工作目錄」；ommd 建議以程序 cwd 為準（與 CC 一致），不按 git root。是否同意？
- OQ-2（Lead＋PM）：計入 read 的 Bash 命令判定。CC 文件僅舉例 `cat`／`head`，未公開完整清單。ommd 建議：白名單制（`cat|head|tail|less|more|bat|sed -n` 且僅單一檔案引數、無重導向），其餘一律不觸發；過寬判定會造成每次 Bash 都掃描路徑、且誤注入擴大 context。是否同意白名單，或改為黑名單／全掃描？
- OQ-3（PM）：按需注入的去重範圍：per session per file（建議） vs per turn。CC 文件未明示，但「load at read time, once」語意與 `/compact` 重置暗示 per session。
- OQ-4（PM）：是否同批一併實作「子目錄 CLAUDE.md 按需載入」（CC 同為 read-time on-demand 機制、共用匹配與注入管線），或獨立 REQ？
- OQ-5（Lead）：symlink 外部規則的批准機制——ommd 目前無 external-import 批准 UI（REQ-117 為 trust prompt 設定面）。本 REQ 暫定「未批准＝不載入＋debug 記錄」；批准互動另案；若 PM/Lead 認為應併入本 REQ，範圍需重估。
- OQ-6（PM）：path-scoped 規則是否要有注入大小上限（如 25KB/檔）與截斷警告，或完全原樣注入（對齊 CLAUDE.md 的 byte-for-byte）？

# 相依

- REQ-008-memory.md（CLAUDE.md 注入、標記格式、`find_project_root` 共用）
- REQ-009-context-compaction.md（FR-182-11 的重置語意）
- REQ-011-config-layers.md（`--setting-sources`、settings 層級與合併語意）
- REQ-116-permissions-rule-validation.md（glob→matcher 心智可參考，但本 REQ 需獨立 glob 引擎含 brace 展開）
- REQ-117-trust-prompt-settings-provenance.md（OQ-5 外部規則批准的可能掛載點）
- REQ-004-hooks.md／REQ-030-hooks.md（`InstructionsLoaded` 類 hook，本 REQ 僅做 debug 輸出，不含 hook）
- REQ-176-session-retention.md（無直接關聯，僅註明 rules 不涉及清掃）

# 建議里程碑

待 PM 裁決（建議 M4；REQ-008 落地後可與 REQ-178 同批評估）。未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。

# 變更紀錄

- 2026-12-05：初版（SA 巡檢新增；來源：https://code.claude.com/docs/en/memory（2026-12-05 讀取，`Organize rules with .claude/rules/` 節）；ommd 現況：無 rules 發現／注入、`claude_md.rs` 僅 5 層 CLAUDE.md、`--setting-sources` 已存在（REQ-011）；與 REQ-008（CLAUDE.md 注入）分工：本 REQ 管 `.claude/rules/` 與 path-scoped 按需載入）。
