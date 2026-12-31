# 功能說明

omd 目前有兩個各自為政、且皆與 Claude Code 不一致的記憶路徑：

1. `ommd memory` 子命令（`crates/oh-my-moda-cli/src/memory.rs`）：讀寫 `~/.claude/projects/<key>/memory/`，`--project` 預設為 `project_key_for(cwd)`（cwd 絕對路徑逐字元替換），**非** CC 的「git 根導出＋worktree 共享」語意；`MEMORY.md` 可維護但會話啟動時**從不注入**。
2. agent run 結束時的自動擷取（SA-046，`crates/oh-my-moda-agent/src/agent.rs` → `tool/memory.rs`）：`MemoryTool` 把對話中 JSON `"summary": "..."` 字串擷取成 `type: project` 的記憶檔；**路徑寫死** `/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda/memory`（`DEFAULT_MEMORY_DIR`），任何專案、任何機器上的 run 都寫進這個目錄（跨專案污染）；`OMD_MEMORY_DIR` 可覆寫（測試用）；`MemoryTool` 未註冊為 agent 工具、不在 permission 清單外顯式出現；失敗僅 `eprintln!`、不影響 run（此語意保留）。

Claude Code 的 auto memory（2026-12-05 讀 https://code.claude.com/docs/en/memory）是完整規格：預設啟用、`autoMemoryEnabled`／`CLAUDE_CODE_DISABLE_AUTO_MEMORY` 可關、`autoMemoryDirectory` 可改位置、`MEMORY.md` 前 200 行或 25KB 於會話啟動注入、topic 檔按需讀、寫入超限仍成功但回傳 error 要求改寫索引、`cleanupPeriodDays` 清掃排除記憶目錄、frontmatter `type: user|feedback|project|reference`＋`modified` ISO 時間戳。

本 REQ 規格化 ommd 對齊上述行為，並與 REQ-008（CLAUDE.md 注入與格式）、REQ-176（`cleanupPeriodDays`）分工：REQ-008 管「指令注入」，本 REQ 管「學習記憶（auto memory）」。

# 現況（2026-12-31，main `30f701c36`）

上一節的「兩個路徑」是初版撰寫時的狀況。

- 已實作（SA-178 第 1 段，PR #1102）：`autoMemoryEnabled` 與停用環境變數（`crates/oh-my-moda-config/src/auto_memory.rs`）；MEMORY.md 帶入與上限（`crates/oh-my-moda-agent/src/auto_memory.rs`）；以 git 根目錄決定專案；關閉時停止自動擷取。
- 未實作（第 2 段，`docs/notes/swe/SA-178.md`）：`autoMemoryDirectory`、`modified` 欄位、超限時寫入報錯、`ommd memory path`、原子寫入、系統提示段落（OQ-4）、`--bare` 時停止自動擷取。
- 讀 `autoMemoryEnabled` 時 managed 檔排第一（`oh-my-moda-config/src/auto_memory.rs:58-63`），符合 FR-178-01。測試覆寫變數現名 `OMMD_MEMORY_DIR`（`oh-my-moda-agent/src/tool/memory.rs:10`），條文的 `OMD_MEMORY_DIR` 為舊名；停用變數另接受 `true`／`yes`／`on`。

# Claude Code 行為（來源）

來源：https://code.claude.com/docs/en/memory（2026-12-05 讀取）。要點（逐字語意）：

- 預設**啟用**（本機會話）。`autoMemoryEnabled`（Any file，boolean）可於任一層關閉；`/memory` 內 toggle 會寫入 user settings（`~/.claude/settings.json`）。背景 session 或由另一 CC session 啟動的 session，toggle 無法重新開啟。
- 自託管（self-hosted）環境預設**關閉**。
- `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`：環境變數停用。
- `autoMemoryDirectory`：Any file 範圍可設；值必須是絕對路徑或 `~/` 開頭；於 project 層（`.claude/settings.json`／`.claude/settings.local.json`）設置時，比照 hooks 之 workspace trust 規則生效（未信任則不生效）；當 `permissions.blockReadsOutsideWorkingDirectories` 為 true 時，repo 提供的 settings 所指定的目錄**完全不讀取、不寫入**（不論它位於何處）。
- 記憶目錄：`~/.claude/projects/<project>/memory/`；`<project>` 由 **git repository** 導出——同 repo 的所有 worktree 與子目錄共用同一目錄；非 git repo 以專案根目錄導出。`CLAUDE_CODE_PROJECT_DIR_NAME`＋`CLAUDE_CONFIG_DIR` 可覆寫 `<project>` 名稱（v2.1.234+）。
- 機器本地；不跨機器／雲端同步。
- `MEMORY.md` 為索引：每行一筆。**會話啟動時載入前 200 行或 25KB（先到者為準）**；其餘 topic 檔不於啟動載入，按需讀取。CLAUDE.md 的 4 MiB 上限不適用 MEMORY.md（適用 200 行／25KB）。
- 寫入後若 MEMORY.md 近限，Claude 會被提醒精簡；若已超限，**寫入仍成功**，但 CC 回傳 error 要求重寫索引（因超限部分下次載入即被丟棄）。
- frontmatter `type`：`user`（角色／偏好）、`feedback`（糾正與確認的做法）、`project`（進行中工作、限期、決策）、`reference`（外部資源位置）。寫入含 YAML frontmatter 時，CC 自動記錄 `modified`（ISO 8601）。
- `cleanupPeriodDays` 的 retention sweep **排除** memory 目錄；MEMORY.md 與 topic 檔常存，直到使用者或 Claude 編輯／刪除。
- subagent 不繼承主對話 auto memory（fork 除外）；subagent 自己的 auto memory 由 subagent `memory` 欄位控制。
- `/memory`：列出／開啟記憶檔、切換 auto memory。

# 使用者故事

作為在 ommd 專案工作的開發者，我希望 ommd 像 Claude Code 一樣：會話開始時自動帶入專案記憶（前 200 行／25KB）、重要決策自動沉澱為記憶檔、`/memory` 或 `ommd memory` 可檢視、關掉開關就完全停止、不同 git repo 的記憶互不污染——不需要為 ommd 再記一套不同的規則。

# 功能需求 (FR)

- FR-178-01：新增設定鍵 `autoMemoryEnabled`（boolean，Any file，預設 `true`）。任一層設 `false` → 停用自動寫入（SA-046 擷取路徑不執行）與 MEMORY.md 注入；手動 `ommd memory` 讀寫不受影響。層級語意依 REQ-011 一般鍵規則（Any file＝各層皆可設、較高優先層勝出）；managed 最高是一般規則，沒有本鍵專屬的特例：managed 有設定時以它為準；managed 沒有設定時，project 層可以關閉（PM 裁決 2026-12-05；lead 2026-12-31 釐清）。
- FR-178-02：環境變數 `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`（與 CC 同名同義）→ 無條件停用（覆寫任何層的 `autoMemoryEnabled: true`）。`=0` 或未設 → 不影響設定。
- FR-178-03：新增設定鍵 `autoMemoryDirectory`（string，Any file，預設 unset）。值必須為絕對路徑或 `~/` 開頭；否則啟動時印一行警告並忽略（退回預設目錄）。於 project／local 層（`.claude/settings.json`／`.claude/settings.local.json`）設置時，比照 hooks 套用 workspace trust：未信任 → 忽略並警告。`permissions.blockReadsOutsideWorkingDirectories: true` 時，**由 repo 提供的設定層**（project/local）所指定的目錄完全不載入、不寫入（user／managed 層指定不受此限）。未設時用 FR-178-04 預設路徑。
  - **安全例外（PM 2027-01-01）：** 由 project／local 層指定的記憶目錄，`.md` 寫入仍要詢問（受保護路徑的記憶例外不套用），比 CC 嚴；理由：repo 可把目錄指向 `~/.claude`，免詢問改寫 `CLAUDE.md`。
- FR-178-04：記憶目錄預設路徑統一為 `<config-dir>/projects/<key>/memory/`，`<key>` 由 **git repo root**（最近含 `.git` 的祖先目錄；worktree 的 `.git` 檔案亦計；reuse `claude_md.rs::find_project_root` 邏輯）以 CC 編碼（非 `[A-Za-z0-9]` → `-`）導出；非 git repo 以 cwd 為根。`ommd memory`（`--project` 未顯式指定時）、MemoryTool、MEMORY.md 注入三處必須使用同一導出函式（新建 `memory_dir_for(cwd, home, settings) -> PathBuf`，取代現行的 cwd 字元替換）。顯式 `--project <name>` 行為不變（向後相容），僅文件註記其不再對應 CC 語意。
- FR-178-05：主會話啟動（含互動、`-p`、`--resume`／`--continue`；注入時機與 REQ-008 FR-008-07 相同）與壓縮後重新載入指示檔時，若 auto memory 啟用且 MEMORY.md 有非空白內容，帶入於 CLAUDE.md 區塊之後、對話歷史之前。上限：**先取前 200 行，再以 25,000 字元截斷**（字元數含換行），只保留完整的行；第一行就超過時切在該行中間。排版與警告照 Claude Code 2.1.357 實測（`docs/architecture/SA-178/cc-2.1.357-memory.txt`）：開頭 `Auto-memory is shown below.`，接 `Contents of <絕對路徑> (user's auto-memory, persists across conversations):`，接 `Each line's leading "> " was added here: leave it out of edits to the file.`，每行加 `> `。超限時在同一區塊末尾加 `> WARNING: MEMORY.md is …`：行數超限寫 `<總行數> lines (limit: 200).`，字元超限寫 `<檔案大小>KB (limit: 24.4KB) — index entries are too long.`，並說明截掉的行數與起始行。不存在或只有空白 → 靜默跳過。topic 檔不帶入；subagent 不帶入（fork 語意另議）。
- FR-178-06：SA-046 自動擷取路徑改走統一解析：`autoMemoryEnabled=false` 或 `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` → 不擷取；否則寫入 FR-178-04/03 解析出的目錄；`OMD_MEMORY_DIR` 保留為測試覆寫的隱藏開關（PM 裁決 2026-12-05；優先級：`OMD_MEMORY_DIR` > `autoMemoryDirectory` > 預設導出；僅測試用途）；**移除** `DEFAULT_MEMORY_DIR` 寫死路徑。寫入 frontmatter：`type` 預設 `project`（沿用現行；PM 裁決 2026-12-05：自動擷取觸發不升級，summary 抽取＋type=project 保留，見 OQ-4）、`metadata.node_type: memory`；新增 `modified: <UTC ISO 8601 `YYYY-MM-DDTHH:MM:SSZ`>`（PM 裁決 2026-12-05，見 OQ-6）。失敗僅警告、不影響 run（沿用 SA-046 語意）。
- FR-178-07：寫入 MEMORY.md 後若超過 200 行或 25,000 字元（同 FR-178-05；`--project` 明示時優先於 `OMMD_MEMORY_DIR`。PM 2027-01-01）：寫入仍成功；對呼叫方（agent／`ommd memory write`）回傳 error，訊息要求重寫索引（一行一筆、細節移至 topic 檔）；不自動改寫索引內容（照 CC；PM 裁決 2026-12-05，見 OQ-3）。此 error 於 agent 路徑走 `warning:` 前綴（不影響 run 成敗）。
- FR-178-08：與 REQ-176 互動：`cleanupPeriodDays` retention sweep 實作時（REQ-176 落地）必須排除 FR-178-04 解析出的 memory 目錄（含 `autoMemoryDirectory` 覆寫值）；MEMORY.md／topic 檔不受 sweep 影響。
- FR-178-09：索引維護一致：`ommd memory write/delete` 與自動擷取皆以同一 `update_memory_index` 路徑維護 MEMORY.md（一行一筆 `- [標題](name.md) — desc`，標題可為 name 或人讀標題，同 CC；去重以檔名為準，排序語意不變。PM 2027-01-01）；刪除記憶檔同步從 MEMORY.md 移除該行。
- FR-178-10：診斷：`ommd memory path` 印出解析後的 memory 目錄絕對路徑（一行）；`ommd memory list` 輸出首行註記 `(auto memory: on|off)`（stderr，不污染 stdout 的索引內容）。
- FR-178-11：注入失敗（權限、編碼、非 UTF-8）→ 警告一行（不含檔案內容）、會話照常啟動（fail-open），與 REQ-008 FR-008-05 同級。

# 非功能需求

- NFR-178-01：MEMORY.md 啟動讀取須 < 50ms（本機檔案）；讀取量有固定上限（現行 1 MiB），不隨檔案大小無限增加。
- N-FR-178-02：不快取 MEMORY.md 跨會話；每會話啟動重新讀取（與 CC 一致）。
- NFR-178-03：`autoMemoryDirectory` 指向的目錄若不存在：`ommd memory write`／自動擷取路徑以 0700 建立；注入路徑視為無記憶（不建立、不報錯）。
- NFR-178-04：寫入的兩個路徑（CLI `memory write`、自動擷取）皆為原子寫（tmp＋rename），避免半寫索引。
- NFR-178-05：不得將記憶內容寫入任何 log／telemetry（含 debug log）；警告僅含路徑與錯誤碼。

# 驗收條件（可測試）

- AC-178-01：無任何設定時，於 git repo 內啟動會話 → 送給模型的內容含 `Auto-memory is shown below.` 區塊，內容為該 repo memory 目錄的 `MEMORY.md`（上限依 FR-178-05）；同一 repo 刪除 `MEMORY.md` → 不含該區塊。
- AC-178-02：repo A 與 repo B（兩個獨立 git repo）各自 `ommd -p` 後，A 的自動擷取檔案只出現在 A 的目錄；B 同理（跨專案不污染）。config dir 以 `CLAUDE_CONFIG_DIR`／等價隔離。
- AC-178-03：`git worktree add` 建立同 repo worktree，兩處 `ommd memory path` 輸出相同（同一 memory 目錄）。
- AC-178-04：`settings.json` 設 `"autoMemoryEnabled": false` → 會話無注入、run 結束無自動擷取；`ommd memory write foo ...` 仍成功（手動路徑可用）。
- AC-178-05：`CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` 且 settings 為 `true` → 仍停用（env 優先）。
- AC-178-06：`autoMemoryDirectory: "~/custom-mem"`（user settings）→ 記憶寫入 `~/custom-mem`；`"./rel"` → 啟動警告且退回預設目錄；`"/abs/path"` → 生效。
- AC-178-07：repo 的 `.claude/settings.json` 設 `autoMemoryDirectory: "/tmp/repo-mem"` 且 `permissions.blockReadsOutsideWorkingDirectories: true` → 不注入、不寫入該目錄；警告含「repo 指定的 memory 目錄已被封鎖」語意；user 層同值設定不受此限。
- AC-178-08：MEMORY.md 為 250 行短行 → 帶入前 200 行，警告含 `250 lines (limit: 200)`；恰 200 行 → 無警告。行數未超限但超過 25,000 字元 → 只帶入完整的行，警告含 `(limit: 24.4KB)`；恰 25,000 字元 → 全部帶入、無警告。
- AC-178-09：自動擷取產生的檔案含 `type:` 與 `modified:` frontmatter；MEMORY.md 新增對應行；再跑一次同內容 → 不重複追加（覆寫或去重，行為需在實作中固定並於 PR 說明）。
- AC-178-10：寫入後 MEMORY.md 超限 → `ommd memory write` exit ≠ 0 且訊息含「重寫索引」；run 不因此失敗（agent 路徑僅警告）。
- AC-178-11：REQ-176 sweep 開啟後，memory 目錄內 `*.md` 不被刪除（整合測試，或 REQ-176 落地後補測）。
- AC-178-12：非 git 目錄以 cwd 導出鍵；`ommd memory path` 穩定可重現。

# 開放問題（PM 裁決 2026-12-05，backlog a1685bb）

- OQ-1【managed 語意】PM 裁決：Any file，沿用一般層級優先序（managed 最高）；managed 沒有設定時 project 層可關閉。FR-178-01 已據此定案。
- OQ-2【注入位置】PM 裁決：注入於 CLAUDE.md 區塊之後、同標記家族、對話歷史之前。FR-178-05 已據此定案。
- OQ-3【超限後行為】PM 裁決：照 CC（不自動改寫索引；write 回 error 要求重寫）。FR-178-07 已據此定案。
- OQ-4【自動擷取觸發】PM 裁決 2026-12-05 原訂「模型自行決定＋四型分類」另案。2026-12-31 改併入 SA-178 第 2 段：加入教模型寫記憶的系統提示段落（CC 2.1.357 原文見 `docs/architecture/SA-178/cc-2.1.357-system-section.txt`）。第 2 段完成前保留現行 summary 抽取＋`type: project`。
- OQ-5【`OMD_MEMORY_DIR` 存廢】PM 裁決：保留為測試專用隱藏開關。FR-178-06 已據此定案。
- OQ-6【`modified` 格式】PM 裁決：UTC ISO 8601（`YYYY-MM-DDTHH:MM:SSZ`）。FR-178-06 已據此定案。
- OQ-7【`/memory` 互動命令】PM 裁決：另案；本 REQ 不含。
- OQ-8【subagent 記憶】PM 裁決：另案；本 REQ 不含。

# 相依

- REQ-008-memory.md（CLAUDE.md 注入與 `ommd memory` 格式對齊；本 REQ 承接其「auto-memory 自動寫入觸發條件」開放問題之一部分）
- REQ-011-config-layers.md（settings 層級；Any file 語意；trust 規則）
- REQ-012-non-interactive.md／REQ-020-interactive.md（注入時機涵蓋 `-p` 與互動）
- REQ-176-session-retention.md（cleanupPeriodDays 排除）
- REQ-011／`claude_md.rs::find_project_root`（git root 導出，可共用）
- PARITY-claude-code.md §8（現況實測與缺口清單）

# 相關但不在本 REQ 範圍

- `CLAUDE_CODE_PROJECT_DIR_NAME`＋`CLAUDE_CONFIG_DIR` 覆寫 `<project>` 目錄名（CC v2.1.234+）——可於實作時順帶支援（同一導出函式），或另案；
- CC 的 `/memory` 互動 UI、subagent `memory` frontmatter、`cleanupPeriodDays` 本身（REQ-176）；
- 記憶內容的跨機器同步（CC 明示 machine-local）。

# 建議里程碑

**PM 裁決 2026-12-05：M4**（backlog a1685bb；Priority=Medium、Source=sa、Pending）。非 M3：M3 已滿（SA-174／SA-175 執行中＋D-015／SA-177 已排定），且本 REQ 規模大、與 M3 無硬依賴。建議在 REQ-008 的 CLAUDE.md 注入落地後實作。**未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。**

# 變更紀錄

- 2026-12-31：FR-178-01、OQ-1 釐清層級優先序（lead 裁決）。
- 2026-12-05：初版（SA 巡檢新增；來源：https://code.claude.com/docs/en/memory（2026-12-05 讀取）；ommd 現況：`tool/memory.rs` 寫死 `DEFAULT_MEMORY_DIR`、SA-046 自動擷取、`ommd memory` 以 cwd 字元替換導出、MEMORY.md 未注入、無 `autoMemoryEnabled`／`autoMemoryDirectory`；與 REQ-008（CLAUDE.md 注入）、REQ-176（cleanupPeriodDays）分工）。
- 2026-12-05：PM 裁決同步（backlog a1685bb）：OQ-1～OQ-8 全數裁決（見「開放問題」節）；里程碑由「待裁決（建議 M3）」改為 M4；FR-178-01/05/06/07 依裁決定案。
- 2026-12-31：回填裁決並核對 main：FR-178-05、NFR-178-01、AC-178-01／08 改為 25,000 字元上限與 CC 2.1.357 的排版、警告（取代 25KB、HTML 註解標記、stderr 警告）；OQ-4 併入第 2 段；新增「現況」節。

# CC 2.1.358 實測：記憶寫入、長路徑 key、免詢問範圍（SA-178 C 段；sa 2027-01-01，`docs/architecture/SA-178/`）

bwrap 斷網、loopback stub、`-p`。

## 專案 key 超過 200 字元
- `slug` ＝ 路徑中每個非 `[A-Za-z0-9]` 字元換成 `-`。長度 ≤200 原樣；>200 取前 200 ＋ `-` ＋ `base36(|h|)`。
- `h` ＝ Java 字串雜湊：`h = (h*31 + c) as i32`，初值 0，`c` 是**原始路徑**（非 slug）的 UTF-16 code unit。
- 四組長路徑（含中文）全部吻合；200 字元不加尾碼、201 加。非 BMP 字元未測（依 UTF-16 推定為兩個 `-`）。

## `modified`
- 用 Write／Edit 寫記憶目錄內、**有 frontmatter** 的 `.md`（含 `MEMORY.md`、子目錄）時，CC 改寫 `metadata`：`node_type: memory`、`originSessionId`、`modified`（UTC，含毫秒）。沒有 `metadata` 就新增；自帶的舊 `modified` 被覆蓋。
- 沒有 frontmatter 的檔案不加。

## `MEMORY.md` 超限
- **寫入成功、`tool_result` 不是錯誤**；另附一則 `system` 訊息 `PostToolUse:Write|Edit hook additional context: …`（CC 內建，非使用者 hook）。
- 超過 200 行或 24.4KB（25,000 字元）：`Error: this write left the memory index at MEMORY.md at 250 lines, over its 200-line read limit. The write succeeded, but everything past the limit is silently dropped …  Rewrite it to under 140 lines now: …`
- 160 行或 20,000 字元起（80%）：`The memory index at MEMORY.md is 161 lines, approaching the 200-line read limit. Compact it to under 140 lines now: …`（字元版目標 17.1KB）。159 行／19,999 字元未測。
- 行數不計 frontmatter；大小按字元（9,000 個中文字無提示）。只檢查 `MEMORY.md`；Bash 寫入不檢查。
- 與 FR-178-07 的差異：CC 是附加訊息、含接近上限的預警。

## 免詢問範圍
| 情境 | 結果 |
|---|---|
| 記憶目錄內 `.md`（default、`plan`、`dontAsk`） | 免詢問 |
| 記憶目錄內非 `.md`（`.sh`、`.json`）、`.git/` 內 | 要詢問 |
| 目錄內指向外部的 symlink | 拒絕寫入 |
| `permissions.deny` 的 `Edit` 規則 | 優先，拒絕 |
| `autoMemoryEnabled: false` | 系統提示無記憶段，但寫該目錄**仍免詢問**且蓋 `modified` |
| `autoMemoryDirectory`（user、project、local、`--settings`） | 相同規則：目錄內 `.md` 免詢問 |
| 未信任工作區的 project 設定 | 不生效（要詢問） |

**安全（待 pm）：** 已信任工作區的 project 設定把 `autoMemoryDirectory` 指到 `~/.claude`，模型可**免詢問寫 `~/.claude/CLAUDE.md`**（影響之後所有專案）；指到專案根目錄可免詢問寫 `CLAUDE.md`。`commands/`、`skills/`、`~/.bashrc` 仍要詢問。建議 ommd 比 CC 嚴：指示檔（`CLAUDE.md`、`AGENTS.md` 等）永不因記憶目錄免詢問，project 層指定的目錄不得涵蓋 `~/.moda`、`~/.claude`。

**PM 裁決（2027-01-01）：**
- 安全：沿用 FR-178-03 安全例外（project／local 指定的目錄寫入仍詢問），不另加規則。
- 長 key 雜湊、Write／Edit 補 `metadata`、記憶目錄內指向外部的符號連結拒絕寫入：照 CC。
- 超限（取代 FR-178-07 對 agent 工具路徑的描述）：照 CC，寫入成功、附提示訊息，含 160 行／20,000 字元起的預警；提示不以 `system` 角色承載外部內容。`ommd memory write` 維持超限回非 0（ommd 自有 CLI，AC-178-10 不變）。

