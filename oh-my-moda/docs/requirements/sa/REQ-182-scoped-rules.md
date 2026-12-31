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
- FR-182-04: **Path-scoped 規則按需注入**：帶 `paths` 的規則不於啟動注入。本會話中下列任一情況，將該規則檔全文注入當前上下文（每會話每檔一次，見 OQ-3）：Read／Write／Edit 工具操作的目標路徑（絕對化後）匹配任一 pattern；或 Bash 工具執行「計入讀取的命令」，且其讀取的檔案匹配。

  **「計入讀取的命令」判定（2026-12-24 依 CC 2.1.358 實測改寫，PM 同日採用；取代 OQ-2 的 2026-12-05 版本）**：採正面列舉，沒有列出的寫法一律不計入。漏判只是晚一點載入規則。
  1. **命令與選項**：每個命令只能有一個檔案引數。數字值不是檔案引數；選項可寫在檔案之後（`head 檔名 -n 5`）。

     | 命令 | 計入的寫法 | 不計入的例子 |
     |---|---|---|
     | `cat` | 沒有選項，或 `-n` | `-A`、`-b`、`-e`、`-s`、`--` |
     | `head`、`tail` | 沒有選項，或 `-n 5`、`-n5`、`-5`、`--lines=5`、`--lines 5`；數字須為正整數 | `-c 100`、`-n 0`、`-n -2`、`-n +3`、`+3`、`-q`、`-v`、`--` |
     | `sed` | 有 `-n`（或 `--quiet`），可加 `-E`，可寫成 `-ne`；腳本只能是單一的 `5p` 或 `1,5p` | 沒有 `-n`；腳本為 `5,$p`、`$p`、`/x/p`、`p`、`1p;3p`、`1,+3p`、`1,5{p}`、`5q`；分開寫的 `-e`；`-i` |
     | `nl` | 沒有選項 | `-ba` |
     | `bat` | 沒有選項，或 `-n` | `-r 1:5` |
     | `grep`、`egrep`、`fgrep` | 樣式加檔案；選項限 `-n`、`-i`、`-w`、`-E`、`-F`、`-H`、`-h`、`-A`、`-B`、`-C`（加數字）、`--line-number`、`--ignore-case`、`--color=never`，短選項可合併；樣式不含 `\|` | `-c`、`-l`、`-o`、`-q`、`-v`、`-r`、`-s`、`-a`、`-z`、`-m`、`-e`、`--` |
     | `rg` | 樣式加檔案；選項限 `-n`、`-i`、`-A`（加數字）；樣式不含 `\|` | `-c`、`-l`、`--no-heading`、沒有檔案 |

     `less`、`more`、`tac`、`awk`、`wc`、`sort`、`cut`、`strings`、`xxd`、`stat`、`diff` 等其他命令不計入。
  2. **命令名稱**：必須直接寫名稱，引號與反斜線照常解析（`'cat'`、`\cat`）；前面可有環境變數指定（`FOO=bar cat f`）。帶路徑的 `/bin/cat`，以及 `command`、`timeout`、`time`、`!`、`xargs`、`bash -c` 之後的命令不計入。
  3. **檔案引數**：引號與跳脫照常解析（`'a b.txt'`、`a\ b.txt`）；相對路徑以執行該命令時的目錄解析，接受絕對路徑、`..` 與 `~/`。含變數、命令替換或未加引號的萬用字元時不計入。
  4. **複合命令**：以 `;`、`&&`、換行連接，或放在 `( )`、`{ }` 內時，每一段都必須是第 1 項的命令（`grep`、`egrep`、`fgrep`、`rg` 除外）或 `echo`、`printf`、`true`；各段讀取的檔案都算。只要有一段不是，整個命令都不計入，例如 `cat f; ls`、`cd sub && cat f`、`cat f && grep x g`。`grep` 與 `rg` 只在單獨執行時計入。
  5. **一律不計入**：含管線、`||`、任何重新導向（包括 `2>&1`、`< f`），或 `if` 等控制結構。`#` 註解忽略；結尾的 `;` 與 `&` 不影響判定。
  6. **執行結果**：整個命令的結束碼必須為 0，且確實讀到指定的內容；`sed` 的行號全部超出檔案時不計入。空檔以 `cat` 讀取仍計入；輸出過長而截斷時也計入。
  7. 符合者，以檔案的絕對路徑做 path-scoped 匹配；`-p`、互動、`--resume` 皆同。經專案內的符號連結目錄讀取時也要能匹配。以專案外的符號連結指回專案時，CC 對 Read 與 `cat` 都不觸發（`r4.txt`，與文件所寫不符），ommd 也不觸發。
  8. debug 記錄一行 `bash-read-match <絕對路徑>` 或 `bash-read-nomatch <原因類別>`（不含命令其他內容）；NFR-182-03 不變。
  9. 白名單擴充須經變更單，不得在實作中自行放寬。語法解析使用 REQ-304（D-172）的解析器，不另寫一套。

  **實測**（隔離 HOME、本機 stub，每個命令讀取專屬檔案與專屬規則，以模型請求中的標記判定）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-182/out/` 的 `r1.txt`、`r2.txt`、`r3.txt`；`r2b.txt` 為重跑，結果相同。`void-*.txt` 的判讀程式有錯，已作廢。沒有測到的事項：`bat` 以同名的替代程式測試；`grep`、`rg` 只測了上表列出的選項。
- FR-182-05: **Glob 語意**：支援 `**`（任意層級）、`*`（單層）、`?`；bracket 表達 `[abc]`／`[a-z]`；brace expansion `{a,b}`（可巢狀、多組相乘，展開後總數計入預算）；`**/` 前綴可匹配頂層；pattern 以規則 base dir 為基準（project 規則＝`.claude` 的父目錄；user 規則＝會話主工作目錄）；`[` 無法解析為 bracket 時該 pattern 不匹配任何檔案、同規則其他 pattern 照常生效；pattern 內以 `\[`（單引號內）表示字面 `[`。匹配對絕對路徑進行，pattern 相對 base dir。
- FR-182-06: **預算**：單一規則檔的 `paths` 清單共用 1,000 個展開後 pattern 與 4 MiB（估算位元組）預算；無 brace 的 pattern 不佔預算；某 pattern 展開後超出預算 → 該 pattern 以未展開形式嘗試匹配（CC 語意），並於 debug 記錄一行；其餘 pattern 不受影響。
- FR-182-07: **Frontmatter 解析**：僅 `paths` 欄位生效，其餘欄位靜默忽略；`paths` 接受 YAML list 或逗號分隔字串；YAML list 的項目同樣以大括號外的逗號切開，所以 `- "a,b.txt"` 不匹配檔案 `a,b.txt`（CC 2.1.358 實測，Read 與 `cat` 相同，`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-182/out/r4.txt`；PM 2026-12-24 採用）；YAML 語法錯誤 → 整個 frontmatter 忽略、規則視為無 `paths`（啟動注入）＋ `--debug` 記錄一行解析錯誤；frontmatter 區塊載入前從內容移除。
- FR-182-08: **Symlink**：規則檔／目錄為 symlink 時照常載入；循環 symlink 以已訪問路徑集合偵測並跳過（debug 一行）。「外部」定義：project 規則＝解析目標不在 project root（`find_project_root`）之內；使用者層（`<home>/.claude/rules/`）的規則連到外部時**直接載入**，不需批准、不受下列白名單限制（CC 2.1.358 實測；含 `paths` 者照常按路徑載入）。外部 project 規則之載入批准採 **settings 白名單制**（無互動 UI；互動批准 defer 至 REQ-117，見「CC 偏差（OQ-5）」）：
  - 新增 settings 鍵 `trustedExternalRules`：字串陣列；元素為絕對路徑，或以 `/` 結尾的目錄前綴（前綴匹配其下所有檔案）。
  - 僅 **managed 與 user** 層可設定；project／project-local 層設定無效（與 REQ-181 OQ-4 同一威脅模型：專案不得自行核准外部規則來源）。
  - 未列入清單之外部 symlink 規則：不載入，debug 記錄 `external-unapproved`。
  - 列入清單：外部規則**僅在無 `paths` 時載入**（帶 `paths` 的外部規則恆不載入）；載入時 debug 記錄 `external-approved`。
  - 網路路徑（UNC `\\…`、`/net/…`、`/Network/…`；`\\wsl$` 除外）：任何設定不得放行，一律不跟隨（本條款優先於 `trustedExternalRules`）。
- FR-182-09: **`--setting-sources`**：`project` 被排除時，project 規則完全不載入（啟動與按需皆然），user 規則不受影響。
- FR-182-10: **`claudeMdExcludes`**：新增此 settings 鍵（任一層可設、陣列跨層合併、絕對路徑 glob）。匹配到的 rules 檔（以連結路徑或目標路徑任一匹配）不載入、不警告；managed 層 CLAUDE.md 不可排除（規則不適用 managed 規則本身以外的檔案類型）。`--add-dir` ＋ `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`：額外目錄的 `.claude/rules/*.md` 載入，但帶 `paths` 者不載入（對齊 CC）。
- FR-182-11: **去重與 compact**：每會話每規則檔僅注入一次（啟動批次＋按需觸發合併計數）；`/compact`（或 REQ-009 等價機制）後，path-scoped 規則的「已注入」標記重置，可於後續回合再次按需注入；無 `paths` 規則的啟動注入語意不變。
- FR-182-12: **診斷**：`--debug` 對每個規則檔輸出一行：`rule loaded (launch|on-demand:<觸發路徑>|excluded|unreadable|frontmatter-error|external-unapproved|external-approved|symlink-loop)`；對齊 CC `InstructionsLoaded` 的資訊量（hook 本體不在本 REQ）。
- FR-182-13: **優先級**：注入順序 user（路徑字典序）→ project（路徑字典序）；同檔案以路徑為鍵去重；user 與 project 規則衝突時不偵測、不報錯（與 CC 一致）。

# 非功能需求

- NFR-182-01：path-scoped 匹配在每次 Read/Write/Edit／Bash 呼叫上額外增加 < 5ms（pattern 預編譯＋快取；每會話只編譯一次）。
- NFR-182-02：規則檔讀取為 UTF-8；非 UTF-8 或讀取錯誤 → 警告一行、跳過該檔、不影響其他規則、不中斷會話。
- NFR-182-03：規則內容不得寫入 log／telemetry／debug 檔（僅路徑與決策）；警告不含檔案內容。
- NFR-182-04：注入內容原樣（byte-for-byte，UTF-8），不截斷（OQ-6 已裁決：不設上限）。
- NFR-182-05：glob 編譯不得有 ReDoS 風險（以 globset 等價庫或自實作線性時間匹配；禁止把未跳脫的 pattern 直接當 regex）。

# 驗收條件（可測試）

- AC-182-01：fixture：`<tmp>/proj/.claude/rules/a.md`（無 paths）＋ fresh `HOME=<tmp>/home` → `ommd -p "…"` 輸出含 a.md 內容（啟動注入），標記含絕對路徑。
- AC-182-02：`home/.claude/rules/u.md`（無 paths）＋ `proj/.claude/rules/p.md`（無 paths）→ 注入區塊中 user 規則區塊先於 project 規則區塊（以標記順序驗證）。
- AC-182-03：`proj/.claude/rules/api.md` 帶 `paths: ["src/api/**/*.ts"]` → 啟動注入**不含** api.md；對 `src/api/x.ts` 執行 Read → 該回合模型可見 api.md 內容（以 marker 字串驗證）；再次 Read 同檔不重複注入（注入計數=1，debug 可查）。
- AC-182-04：同一 api.md，Write 到 `src/api/y.ts` 亦觸發注入；對 `src/other/z.ts` 不觸發。
- AC-182-05（FR-182-04，Bash 觸發；PM 2026-12-24 採用）：每個命令讀取專屬的檔案與規則，避免去重影響判定。`f`、`g` 各有 12 行，都含 `x`。
  - 觸發：`cat f`、`cat -n f`、`cat 'f'`、`cat <絕對路徑>`、`head f`、`head -n 5 f`、`head -n5 f`、`head -5 f`、`head --lines=5 f`、`head f -n 5`、`tail -n 20 f`、`sed -n '1,5p' f`、`sed -n 5p f`、`sed -ne 1p f`、`nl f`、`grep -n x f`、`grep -A 3 x f`、`rg x f`、`FOO=bar cat f`、`(cat f)`、`cat f; echo x`、`echo x && cat f`。
  - 觸發兩個檔案：`cat f && cat g`、`head -n 5 f && head -n 5 g`。
  - 不觸發，選項或命令不在列舉內：`head -c 100 f`、`tail -c 100 f`、`tail -n +3 f`、`head -q f`、`head -n 0 f`、`cat -A f`、`cat -- f`、`sed -n '5,$p' f`、`sed -n '/x/p' f`、`sed 1,5p f`、`sed -i s/a/b/ f`、`grep -c x f`、`grep -l x f`、`less f`、`more f`、`awk 1 f`、`wc -l f`、`/bin/cat f`、`timeout 5 cat f`。
  - 不觸發，語法或結果不符：`cat f g`、`cat f | head`、`cat f > /dev/null`、`cat f 2>&1`、`cat < f`、`cat f || true`、`cat $PWD/f`、`cat $(echo f)`、`cat f*`、`cd sub && cat ../f`、`cat f; ls`、`cat f && grep x g`、`grep -n x f; echo x`、`grep nomatch f`、`cat f; false`、`sed -n '100,200p' f`。
  - `bash-read-match` 與 `bash-read-nomatch` 的 debug 行各驗證一次。
- AC-182-06：`paths: "src/**/*.{ts,tsx}"`（逗號分隔字串）與 YAML list 兩種寫法皆生效；`[` 不成對（`photos [2024/**`）→ 該 pattern 不匹配、同清單其他 pattern 正常。
- AC-182-07：brace 展開預算：構造 1,001 個 `{a,b}` 展開的 rule → 超出預算的 pattern 以未展開形式處理（不匹配含 brace 的字面名以外的檔案），不 panic、session 正常。
- AC-182-08：frontmatter 的 `paths: [unclosed` 是文字樣式 `[unclosed`（解析失敗後把單行值加引號再試），規則**不在**啟動時注入，也不匹配任何檔案（CC 2.1.358 實測）。對照：清單項目寫成 `- **/*.ts` 使整個 frontmatter 失效 → 啟動時注入，`--debug` 輸出解析錯誤一行。網路路徑仍一律不跟隨。
- AC-182-09：`--setting-sources` 排除 `project` → project 規則（含按需）不載入；user 規則照常。
- AC-182-10：`claudeMdExcludes: ["<abs>/proj/.claude/rules/**"]` → 該目錄規則不注入；對 symlink 規則以連結路徑與目標路徑各測一次。
- AC-182-11：symlink 規則：
  - (a) 外部 symlink 的 project 規則**未**列入 `trustedExternalRules` → 不載入、debug 一行 `external-unapproved`；目錄內 symlink → 正常載入；循環 symlink（a→b→a）→ 不掛起、debug 記錄；網路路徑 symlink → 一律不跟隨，即使白名單列入亦同。
  - (b) 外部 symlink 規則列入 **user 層** `trustedExternalRules`：絕對路徑一筆、目錄前綴（結尾 `/`）一筆各驗證 → 該無 `paths` 規則注入、debug `external-approved`；帶 `paths` 的外部規則仍不注入；**project 層**設同鍵 → 無效（同一外部規則不注入）；managed 層設同鍵 → 有效（同 user 層行為）。
  - (c) 使用者層的外部 symlink 規則、不設白名單 → 照常載入。對照：同一外部目標改由 project 規則連結 → 不載入。
- AC-182-12：`/compact` 後再次 Read 匹配檔案 → path-scoped 規則再次注入（去重重置）。
- AC-182-13：規則檔含非 UTF-8 → 警告一行、會話正常、該規則跳過。
- AC-182-14：`--add-dir <dir2>` ＋ `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` → dir2 無 `paths` 規則載入、dir2 有 `paths` 規則不載入。

# 開放問題（2026-12-05 全部裁決完畢）

- OQ-1（PM，已裁決）：User-level 規則的 base dir——以程序 cwd 為準（與 CC 一致），不按 git root。
- OQ-2（Lead＋PM，2026-12-05 裁決採**白名單制**；判定內容 2026-12-24 依實測改寫，PM 同日採用）：當時因 CC 未公開清單而由 ommd 自定。CC 2.1.358 的實測範圍已寫入 FR-182-04，仍為正面列舉，擴充須經變更單。
- OQ-3（PM，已裁決）：按需注入去重範圍＝**per session per file**。
- OQ-4（PM，已裁決）：子目錄 `CLAUDE.md` 按需載入另立 REQ，不併入本 REQ。
- OQ-5（Lead 裁決、PM 確認，2026-12-05；見 handoff/SA-182-ruling-lead.md）：symlink 外部規則批准採 **settings 白名單制**：新增 `trustedExternalRules`（絕對路徑或結尾 `/` 之目錄前綴；僅 managed／user 層可設，project／project-local 層無效）；白名單僅放行**無 `paths`** 的外部規則，帶 `paths` 者恆不載入；網路路徑任何設定不放行；互動批准 defer 至 REQ-117。見 FR-182-08。
- OQ-6（PM，已裁決）：path-scoped 規則不設注入上限，byte-for-byte 原樣注入。

# CC 偏差（相對 Claude Code 之刻意差異）

- **外部 symlink 規則批准（OQ-5，2026-12-05 Lead 裁決，PM 確認分岔點採白名單制）**：CC 以互動批准授權外部規則（批准後僅無 `paths` 規則載入）；ommd 本 REQ 不做互動批准 UI，改以 managed／user 層 settings 白名單 `trustedExternalRules` 靜態授權（project／project-local 層不可設）；互動批准 defer 至 REQ-117（trust prompt 設定面）落地後另案評估補充層（當次會話允許集、不落盤）。偏差理由：ommd 目前無外部匯入批准 UI，為本 REQ 新建跨平台互動提示＝範圍爆炸且會卡住本 REQ 交付；白名單約數十行實作即可覆蓋「共享 team rules 目錄（symlink 至 `/opt/team-rules/`）」之主要情境。CC 語意中「批准後僅無 `paths` 規則載入」保留不變（帶 `paths` 的外部規則恆不載入）；網路路徑一律不跟隨亦保留。

# 相依

- REQ-008-memory.md（CLAUDE.md 注入、標記格式、`find_project_root` 共用）
- REQ-009-context-compaction.md（FR-182-11 的重置語意）
- REQ-011-config-layers.md（`--setting-sources`、settings 層級與合併語意）
- REQ-116-permissions-rule-validation.md（glob→matcher 心智可參考，但本 REQ 需獨立 glob 引擎含 brace 展開）
- REQ-117-trust-prompt-settings-provenance.md（外部規則互動批准的未來掛載點；本 REQ 的外部規則批准已定案為 `trustedExternalRules` 白名單，見 FR-182-08）
- REQ-004-hooks.md／REQ-030-hooks.md（`InstructionsLoaded` 類 hook，本 REQ 僅做 debug 輸出，不含 hook）
- REQ-176-session-retention.md（無直接關聯，僅註明 rules 不涉及清掃）

# 建議里程碑

待 PM 裁決（建議 M4；REQ-008 落地後可與 REQ-178 同批評估）。未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。

# 變更紀錄

- 2026-12-31：FR-182-08（使用者層外部連結直接載入）、AC-182-08、AC-182-11 依 CC 2.1.358 實測更正（backlog SA-182 lead 指示、`docs/notes/swe/SA-182.md`）。
- 2026-12-24：lead 提報 `head -n 5 檔名` 的 `5` 會被算成檔案引數。以 CC 2.1.358 實測 300 多例後，改寫 FR-182-04 的 Bash 判定與 AC-182-05。與舊條文相反的結果：`less`、`more`、`/bin/cat`、`head -c`、含 `$` 或樣式的 `sed -n` 不觸發；`nl`、`grep`、`rg`、`FOO=bar cat f`、以 `;` 或 `&&` 連接 `echo` 的命令會觸發。PM 同日採用（e706271fd），複合命令列入第一版。
- 2026-12-05：初版（SA 巡檢新增；來源：https://code.claude.com/docs/en/memory（2026-12-05 讀取，`Organize rules with .claude/rules/` 節）；ommd 現況：無 rules 發現／注入、`claude_md.rs` 僅 5 層 CLAUDE.md、`--setting-sources` 已存在（REQ-011）；與 REQ-008（CLAUDE.md 注入）分工：本 REQ 管 `.claude/rules/` 與 path-scoped 按需載入）。
- 2026-12-05（修訂，依 handoff/SA-182-ruling-lead.md）：OQ-2 定案（Lead＋PM，白名單制）→ FR-182-04 展開判定子項 1–8、AC-182-05 改寫；OQ-5 定案（Lead 裁決、PM 確認採白名單制）→ FR-182-08 改寫（新增 settings 鍵 `trustedExternalRules`：絕對路徑／目錄前綴白名單、僅 managed／user 層可設、外部規則僅無 `paths` 者可載入、帶 `paths` 恆不載入、網路路徑恆不跟隨、互動批准 defer 至 REQ-117）、AC-182-11 拆 (a)/(b)、新增「CC 偏差」節、FR-182-12 debug 值增 `external-approved`；OQ-1／OQ-3／OQ-4／OQ-6 依 PM 裁決標記已裁決；開放問題節全數結案。
