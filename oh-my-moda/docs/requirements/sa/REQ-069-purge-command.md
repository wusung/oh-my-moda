# 功能說明
`claude purge [path]` 子命令從本機永久刪除指定專案的 Claude Code 資料：會話逐字稿（transcripts）、任務（tasks）、檔案歷史（file history），以及 `~/.claude.json` 中該專案的項目。只影響本機，不涉及遠端服務。這是 oh-my-moda 資料生命週期管理的一部分：使用者必須能徹底清除其專案的 AI 工作痕跡。

# Claude Code 行為（來源）
基於 `claude purge --help` 實際輸出：
- `claude purge [path]`：刪除指定專案路徑對應的本機 Claude Code 資料；`path` 省略時預設為當前目錄。{: .claude-help}
- `--all`：刪除所有專案的資料；與 `[path]` 互斥。{: .claude-help}
- `--dry-run`：只列出將被刪除的項目，不實際刪除。{: .claude-help}
- `-i, --interactive`：逐項詢問是否刪除。{: .claude-help}
- `-y, --yes`：跳過確認提示。{: .claude-help}

補充來源（2026-12-23）：
- 文件（https://code.claude.com/docs/en/claude-directory「Clear local data」）：刪除 `projects/` 下的逐字稿與自動記憶、各會話的 `tasks/`、`debug/`、`file-history/`、`history.jsonl` 中該專案的提示，以及 `~/.claude.json` 的專案條目。scratchpad 在暫存目錄，purge 不刪。
- 實測（CC 2.1.356，隔離 HOME、本機 stub、假金鑰）：

| 情境 | 結果 |
|---|---|
| `purge <path> -y`，`~/.claude.json` 另有 `mcpServers` 等鍵與別的專案條目 | 只移除該專案條目，其他鍵與條目都在；`--all -y` 則 `projects` 變成空物件，其他鍵都在 |
| 專案目錄內有使用者的 `tasks/`、`transcripts/`、`file-history/` | 都還在，計畫也沒有列出 |
| `~/.claude.json` 是符號連結 | 連結仍在，更新的是連結目標 |
| `~/.claude.json` 不是合法 JSON | exit 1，原檔不變，另存一份損毀備份；沒有列出計畫，也沒有刪除 |
| 專案子目錄 `p/sub` 的會話 | 一併刪除 |
| 名稱相近的專案 `p-2` 的會話 | 不受影響 |
| 該專案有會話正在執行 | 逐字稿一併刪除，沒有警告；會話之後如何繼續寫入，未證實 |

補充實測（CC 2.1.357，2026-12-23，隔離 HOME、獨立 PID 命名空間、本機 stub、假金鑰；SA-344）：

| 情境 | 結果 |
|---|---|
| 專案有兩個 `--bg` 工作，一個正在執行 `sleep 60`，一個閒置；`purge <path> -y` | 結束碼 0。逐字稿、專案條目、`history.jsonl` 中的提示都刪除。工作沒有停止，`sleep 60` 繼續執行；`claude agents`、`logs`、`stop` 仍可使用。計畫、摘要都沒有提到背景工作 |
| 同上，兩個工作都先 `claude stop` | 結果相同。`~/.claude/jobs/<id>/state.json` 不論執行中或已停止都沒有刪除，仍含 prompt |
| 會話有 `debug/<id>.txt`、`tasks/<id>/`、`file-history/<id>/`、`projects/<key>/<id>/tool-results/` | 都刪除 |
| `usage-data/`（insights 報告與每會話分析）、`paste-cache/`、`plans/`、`session-env/`、`todos/`、`jobs/` | 都保留，輸出沒有提到 |
| `~/.claude.json` 另有子目錄 `p/sub` 的條目 | 保留；只移除路徑完全相同的條目。計畫說明該條目含 trust、history、MCP servers |

# 使用者故事
作為開發者，我希望在離開或移交專案時能徹底刪除該專案在本機的 AI 工作紀錄（會話、任務、檔案歷史），以保護隱私並符合資料最小化原則。背景工作的啟動參數與輸出也包含在內。

# 功能需求 (FR)
- FR-069-01：系統必須實作 `claude purge [path]`，`path` 預設為當前工作目錄；刪除對象為：該專案的 transcripts、tasks、file history，以及 `~/.claude.json` 中該專案的項目條目。各類資料的位置與範圍見 FR-069-08～12。
- FR-069-02：系統必須實作 `--all`：刪除本機所有專案的上述資料；與 `[path]` 同時指定時必須報錯退出。
- FR-069-03：系統必須實作 `--dry-run`：輸出將刪除的項目清單（路徑與類別），不刪除任何檔案，不修改 `~/.claude.json`。
- FR-069-04：系統必須實作 `-i, --interactive`：逐項詢問（y/N），預設不刪除。
- FR-069-05：系統必須實作 `-y, --yes`：跳過所有確認；未給 `-y` 且非 `--dry-run` 時必須顯示摘要並要求確認，非互動環境下拒絕執行（不得靜默刪除）。
- FR-069-06：刪除前必須解析 `[path]` 為絕對路徑並正規化（符號連結、尾隨斜線），以確保比對到正確的專案條目。專案目錄已不存在時，仍以原路徑清除對應的 project entry 與 transcripts，不因此報錯；只有找不到任何對應的 project data（無條目可清除）時，才以結束碼 1 結束。
- FR-069-07：操作完成必須輸出刪除摘要（刪除項目數、釋放空間估計、失敗項目與原因）。
- FR-069-08（`~/.claude.json` 只移除條目；D-165）：這個檔案與 Claude Code 共用。`purge <path>` 只移除 `projects` 中該專案的條目，`--all` 只清空 `projects`；其他頂層鍵與其他專案條目的內容必須原樣保留，包含 ommd 不認得的鍵。寫入須為原子操作並保留檔案權限；該檔是符號連結時更新連結目標，不取代連結。
- FR-069-09（不刪專案目錄內的檔案；D-165）：purge 不得刪除專案目錄內的任何檔案，也不得在計畫或 `--dry-run` 列出。專案內的 `tasks/`、`transcripts/`、`file-history/` 是使用者的檔案。`~/.claude/projects/` 下只處理 `<key>/` 內的上述資料。
- FR-069-10（JSON 無效時不寫入）：`~/.claude.json` 無法解析、或頂層或 `projects` 不是物件時，不得寫入該檔，須在刪除任何資料之前停止整個命令，什麼都不刪；輸出檔案路徑與原因，結束碼非零。`--dry-run` 相同。檔案不存在時視為沒有條目，照常處理其他資料。
- FR-069-11（備份不得互相覆蓋）：每次修改 `~/.claude.json` 前，把原內容另存為新的備份檔，檔名不得與既有備份重複；備份權限不得比原檔寬。摘要須印出備份路徑，並說明其中仍含已移除的專案條目。備份檔名格式與保留份數由 Lead 決定（CC 放在 `~/.claude/backups/`，最多 5 份）。
- FR-069-12（ommd 自己的會話）：purge 必須刪除 ommd 會話目錄（預設 `~/.moda/sessions/`；設有 `OMMD_SESSIONS_DIR` 時用該目錄）內屬於該專案的會話，即 `<id>.messages.jsonl` 與 `<id>.json`，先刪前者再刪後者。
  - (a) **歸屬**：紀錄檔的 `cwd` 正規化後等於專案路徑或在其下（照 CC 含子目錄），以路徑元件比對；`/work/app` 不得包含 `/work/app-2`。`cwd` 目錄已不存在時，以字面正規化比對。
  - (b) **無法判定**：沒有 `cwd`、紀錄檔無法解析、或只有 `.messages.jsonl` 而沒有紀錄檔 → `purge <path>` 保留，並在計畫與摘要列出數量與原因，不得猜測歸屬。
  - (c) `--all` 刪除目錄內所有符合會話檔名格式的檔案，包含 (b) 的檔案；其他檔案不動。
  - (d) **執行中的會話**：照 CC，一併刪除，不偵測也不略過。計畫須加一行提醒：仍在執行的會話會繼續寫入，請先結束再執行 purge（提醒為 **ommd 自訂**）。
  - (e) 執行中的會話發現紀錄檔已被刪除時，不得中斷；再次寫入須同時重建含 `cwd` 的紀錄檔，讓下次 purge 找得到（**ommd 自訂**）。
  - (f) 每個會話在計畫中各列一項，`-i` 逐項詢問；`--dry-run` 與實際執行的清單一致（NFR-069-04）。
- FR-069-13（scratchpad）：purge 不刪除 scratchpad（照 CC，見 REQ-197 FR-197-04）；計畫須說明它由保留期清理處理。
- FR-069-14（計畫檔與不清除的資料）：
  - (a) 預設計畫目錄 `~/.moda/plans/` 內的 `<session-id>-<seq>.md`，只有 `<session-id>` 屬於本次要刪除的會話時才一併刪除，並列入計畫。`--all` 也依此規則。
  - (b) 使用者以 `permissions.plansDirectory` 指定的目錄可能在專案內，其中的檔案不刪（FR-069-09 優先），只在輸出中說明目錄位置。
  - (c) `~/.moda/checkpoints/`、貼上快取與 insights 的使用資料目錄（預設 `~/.claude/usage-data/`，可由 `OMMD_USAGE_DATA_DIR` 改變）不刪；計畫與摘要須說明這些位置仍可能留有專案內容。後者照 CC（實測保留），由 `cleanupPeriodDays` 清理。
- FR-069-15（背景工作階段；SA-344）：purge 必須刪除背景工作階段目錄（預設 `~/.moda/background-sessions/`；設有 `OMMD_BACKGROUND_SESSIONS_DIR` 時用該目錄）內屬於該專案的 `<id>.log` 與 `<id>.json`，先刪前者再刪後者；前者刪除失敗時保留後者，讓下次 purge 找得到。CC 不刪這類紀錄，刪除是 PM 裁決（2026-12-23）。
  - (a) 歸屬、無法判定、`--all`、`-i`、`--dry-run` 依 FR-069-12 (a)(b)(c)(f)。只處理檔名為 `<UUID>.json`、`<UUID>.log` 的檔案；只有 `.log` 而沒有紀錄檔屬於無法判定。
  - (b) **只刪該目錄內的輸出檔**：依 `<id>` 組出路徑，不採用紀錄中的 `log_path`。`log_path` 指到別處時，該檔不得刪除，並在計畫與摘要列出其路徑。`<id>.log` 或 `<id>.json` 是符號連結時只刪連結，不動目標。
  - (c) **執行中**：以現有的行程身分檢查判定（PID 加啟動時間），與 `ommd stop`、`ommd rm` 共用。執行中的紀錄與輸出檔都保留，在計畫與摘要逐項列出短 id，並提示先執行 `ommd stop <短 id>` 再 purge；`--all` 與 `-i` 也相同，`-i` 不詢問這些項目。保留不影響結束碼。CC 沒有可依的行為（只有不處理），此為 **ommd 自訂**（PM 預設）。
  - (d) 紀錄寫著執行中但行程已不存在、或 PID 已被其他行程使用：視為已結束，照常刪除。紀錄寫著執行中但還沒有 PID（剛啟動）：視為執行中。
  - (e) 顯示計畫與實際刪除之間工作可能重新啟動，刪除每一項前須再檢查一次；已在執行就改為保留，並列入摘要。
  - (f) 執行中工作的對話仍依 FR-069-12 (d) 刪除，與 CC 實測相同；purge 不停止任何行程，也不刪除 worktree。
- FR-069-16（ommd 的專案條目；SA-344）：CC 移除的專案條目含 MCP 伺服器與信任。ommd 存在另外兩個檔案，必須一併處理：
  - (a) `~/.ommd.json` 的 `projects.<路徑>`（local scope 的 MCP 伺服器，可能含環境變數與金鑰）：依 FR-069-08、10、11 處理，與 `~/.claude.json` 相同，包含無效 JSON 時整個命令停止、什麼都不刪。`purge <path>` 只移除正規化後路徑相同的條目，不含子目錄（照 CC）。
  - (b) `~/.config/ommd/trusted-folders`：`purge <path>` 移除路徑相同的行；上層或子目錄的行保留。`--all` 移除所有路徑行。註解、空行與其他行原樣保留；原子寫入，權限維持 0600；檔案是符號連結時更新目標。計畫須說明移除後該專案會回到未信任。不另做備份。
- FR-069-17（工具輸出存檔；SA-344）：刪除會話時一併刪除 `<sessions 目錄>/<id>/tool-results/`（REQ-294 FR-294-07），照 CC。不跟隨符號連結；`<id>/` 內有不認得的內容時保留該內容。它與會話同屬一個計畫項目，並在會話紀錄檔之前刪除。
- FR-069-18（沒有對應檔案的類別）：ommd 目前沒有提示歷史檔，也沒有預設的 debug log；`--debug-file` 指定的檔案由使用者管理，purge 不刪。`~/.moda/interrupts/` 只有 PID 與會話 id，不處理。日後新增這類檔案時，須同時納入 purge。

## 自動記憶（D-376；sa 2027-01-01）

**CC 2.1.358 實測**（bwrap 斷網、假 HOME；`docs/architecture/D-376/`。`cc-2.1.358.txt` 尾端的 Traceback 是探針錯誤，該段由 `cc2-2.1.358.txt` 補跑）：

| 情境 | 結果 |
|---|---|
| 記憶位置：git 庫根、子目錄、外部 linked worktree、庫內 `.claude/worktrees/`、經符號連結進入 | 同一個 `~/.claude/projects/<庫根 key>/memory/` |
| 非 git 目錄與其子目錄 | 各自一個 key |
| key | 非英數字元換 `-`（`專案`、`筆記` 撞成同一 key）；超過 200 字元時截斷並接短雜湊 |
| `autoMemoryDirectory`（user、project、local、`--settings`） | 絕對路徑或 `~/` 生效；相對路徑不生效、不報錯 |
| `purge <庫根>` | 刪整個 `<key>/`（含 `memory/` 內所有檔案，非 `.md` 也刪）與子目錄、庫內 worktree 的逐字稿。外部 worktree 仍有會話時保留其逐字稿並列出，**記憶照刪** |
| `purge <子目錄>`、`purge <worktree>`（庫內、庫外） | 只刪自己的逐字稿；記憶保留：`Memory stays in <dir>` ＋ `It belongs to <庫根>, whose subfolders and worktrees share it.` |
| `purge <另一專案>` | 本專案記憶不動 |
| `purge --all` | 刪整個 `projects/`，含只有記憶的孤兒 key |
| 指定路徑只剩記憶（無逐字稿） | 照樣列入並刪除 |
| `memory` 本身是連結 | 只刪連結，目標不動：`Memory may stay in <目標>`／`<連結> is only a link to it. Check what's there before you delete it.` |
| `memory/` 內的檔案或目錄連結 | 只刪連結，目標不動，逐一印同樣說明 |
| `<key>` 是連結 | 不穿過連結：連結與目標都保留，結束碼 1（`--all` 印 `… is a link`，其餘項目照刪） |
| 設了 `autoMemoryDirectory` | 自訂目錄不刪（含 `--all`）：`Memory stays in <dir>` ＋ `autoMemoryDirectory in user settings sets this folder. Other projects may share it.`（`--all`：`Check what's there before you delete it.`） |
| 兩路徑撞 key | 逐字稿只刪指定路徑的那份；`memory/` 保留：`These stay, because they may belong to <另一路徑>:` |

計畫中記憶與逐字稿同列一項：`project transcripts (.jsonl) and memory/`。`--dry-run` 不改任何檔案。

**功能需求**（ommd 的記憶目錄與 CC 共用同一路徑）

- FR-069-19（刪除範圍）：`purge <path>` 在 `<path>` 是記憶歸屬的根（git 庫根，或非 git 的該目錄）時，刪除 `~/.claude/projects/<key>/memory/`，計畫與 `--dry-run` 列出；`--all` 刪所有 `memory/`，含孤兒 key 與 `ommd memory --project` 建立者。
- FR-069-20（共用保留）：`<path>` 是子目錄或 worktree 時不刪記憶，印上表的 `Memory stays in` 兩行。撞 key（已知專案中另有路徑編碼相同）時保留記憶並印另一路徑。
- FR-069-21（連結）：`memory` 或其內部的連結只刪連結、印說明；`<key>` 是連結時不穿過、該項列失敗、結束碼 1，其他項目照做。
- FR-069-22（自訂位置）：`autoMemoryDirectory`、`OMMD_MEMORY_DIR` 指定的目錄不刪，只印說明；刪除目標只由 `HOME` 與指定路徑組成。
- FR-069-23（共用警告；ommd 自訂，PM 預設）：刪除記憶的計畫須註明該記憶與 Claude Code 共用。

**驗收**（每例只差一項；`HOME` 必須是暫存目錄內的絕對路徑）

- AC-069-20：`purge app -y` → `app` 的 `memory/` 刪除、`app-2` 的保留；對照 `purge app/sub -y`、`purge app-wt -y` → 記憶保留並印兩行說明。
- AC-069-21：`--all -y` 刪除只有 `memory/` 的孤兒 key；`--all --dry-run` 不變任何檔案。
- AC-069-22：`memory` 是指向外部目錄的連結 → 連結消失、外部檔案不變；對照真目錄 → 全刪。
- AC-069-23：`<key>` 是連結 → 目標內檔案全在、結束碼 1。
- AC-069-24：`~/.claude/settings.json` 設 `autoMemoryDirectory` → 該目錄不變並印說明。
- AC-069-25：`專案`、`筆記` 撞 key，`purge 專案 -y` → `memory/` 保留。

**ommd 現況（讀碼）：** `purge.rs:96-100` 只處理 `transcripts`／`tasks`／`file-history`，不處理記憶。記憶路徑 `agent/src/tool/memory.rs:34-100`：庫根推導與 CC 一致；key 不截斷（超長路徑與 CC 不同）；不讀 `autoMemoryDirectory`。

**未測：** `-i` 對記憶項的提示、非 git 父目錄 purge 時子目錄的記憶、`CLAUDE_CONFIG_DIR`。另：CC 省略 `path` 時需要終端機挑選專案（非 TTY 結束碼 1），與 FR-069-01「預設 cwd」不同，不在 D-376 範圍。

# 非功能需求 (NFR)
- NFR-069-01：本命令只刪除本機資料，絕不發起網路請求。
- NFR-069-02：刪除 `~/.claude.json` 時必須先備份（FR-069-11），失敗時還原，避免 JSON 損毀導致所有專案設定遺失。
- NFR-069-03：檔案刪除失敗（權限不足、被佔用）不得中斷其餘項目（只適用個別檔案刪除失敗；`~/.claude.json` 無效時依 FR-069-10 整個停止）；全部失敗項彙總於結尾報告，退出碼非零。
- NFR-069-04：`--dry-run` 輸出的項目清單必須與實際執行時將刪除的清單一致（同一程式路徑，僅跳過 unlink/write）。

# 驗收條件（可測試）
- AC-069-01：建立含假資料的測試專案後執行 `ommd purge <path> --dry-run`，輸出列出 transcripts/tasks/file history/`~/.claude.json` 項目，且 `~/.claude.json` 內容與執行前逐位元組一致。
- AC-069-02：執行 `ommd purge <path> -y` 後，該專案的 transcripts/tasks/file history 目錄不存在，`~/.claude.json` 不含該專案條目，其他專案條目不受影響。
- AC-069-03：`ommd purge --all --dry-run` 列出所有專案項目；實際 `--all -y` 後 `~/.claude.json` 不含任何專案條目。
- PM 裁決（2027-01-01）：`--all` 全無資料時維持 exit 0（FR-069-06 的 exit 1 只適用指定路徑）；資料目錄為 `HOME` 下的 `.claude`；保留 `Not deleted` 與 `Kept` 說明；非 TTY 且沒有 `-y` 維持拒絕。
- AC-069-04：非互動環境（stdin 非 TTY）執行 `ommd purge <path>`（無 -y/--dry-run）必須以非零退出且不刪除任何檔案。
- AC-069-05：`ommd purge /nonexistent -y`、以及對存在但沒有任何 project data 的目錄執行 `purge <dir> -y`／`--dry-run` → 結束碼 1，訊息 `No ommd project data found for <絕對路徑> under <資料目錄>.`（照 CC 的 `No Claude Code project data found for …`，只換產品名；理由是沒有資料，不是路徑不存在）。`ommd purge --all <path> -y` 非零退出並說明互斥（CC：`Use either a path or --all, not both.`，結束碼 1）。
- AC-069-19（專案目錄已刪除仍清除）：`ommd purge <已刪除資料夾路徑> -y`，該路徑在 `~/.claude.json` 有 project entry → exit 0，條目與 transcripts 被清除；不因路徑不存在而報錯。
- AC-069-06（其他鍵不變）：`~/.claude.json` 含 `mcpServers`、`numStartups`、一個自訂鍵與兩個專案。`purge <path> -y` 後，除該條目外解析結果與執行前相同；`--all -y` 後只有 `projects` 變成 `{}`。
- AC-069-07（專案檔案）：專案根目錄有使用者的 `tasks/main.yml`、`transcripts/x`、`file-history/x`：`--dry-run` 不列出，`-y` 與 `--all -y` 後內容不變。
- AC-069-08（無效 JSON）：`~/.claude.json` 內容為 `{ bad`、`[]`、`{"projects":[]}` 各測一次 → 結束碼非零，該檔逐位元組不變，stderr 含檔案路徑；該專案的 `~/.claude/projects/<key>/` 資料與 ommd 會話檔也都還在。
- AC-069-09（備份與寫入）：同一秒內對兩個專案各 purge 一次 → 有兩份備份，第一份內容等於最初的檔案。`~/.claude.json` 為符號連結且目標權限 0600 → 連結仍在，目標與備份的權限都是 0600。
- AC-069-10（ommd 會話）：以 `ommd -p` 在 `app`、`app/sub`、`app-2` 各建一個會話，再執行 `purge app -y` → 前兩個的紀錄檔與逐字稿都刪除，搜尋會話目錄找不到其提示內容；`app-2` 的兩個檔案逐位元組不變。
- AC-069-11（無法判定）：會話目錄放入沒有 `cwd` 的紀錄、無效 JSON 的紀錄、孤兒逐字稿與 `notes.txt`。`purge <path> -y` 後都還在，輸出列出保留數量；`--all -y` 後只剩 `notes.txt`。
- AC-069-12（執行中）：互動會話閒置時，從另一個終端 `purge <path> -y` → 結束碼 0，該會話的檔案已刪除，輸出含提醒。再於該會話送一則訊息 → 正常回覆，且重新產生含 `cwd` 的紀錄檔；再次 purge 可清除。
- AC-069-13（計畫檔）：`~/.moda/plans/` 有本專案會話 A 與另一專案會話 B 的計畫檔，`checkpoints/` 有一個檔案。`purge <A 專案> -y` 後只有 A 的計畫檔被刪除，輸出說明 checkpoints 與貼上快取未清除。改以 `plansDirectory` 指到專案內的目錄再測 → 該目錄的檔案都還在，輸出列出目錄位置。
- AC-069-14（背景工作階段）：以 `ommd --bg` 在 `app`、`app/sub`、`app-2` 各建一個工作，結束後執行 `purge app --dry-run` → 列出前兩個，檔案都還在；再執行 `purge app -y` → 前兩個的 `.json`、`.log` 都刪除，搜尋該目錄找不到其 prompt；`app-2` 的兩個檔案逐位元組不變。以 `OMMD_BACKGROUND_SESSIONS_DIR` 指到另一個目錄重做，結果相同，且預設目錄不受影響。
- AC-069-15（執行中的背景工作）：工作執行中時 `purge <path> -y` → 結束碼 0，行程仍在執行，兩個檔案都在，輸出含短 id 與 `ommd stop`；`--all -y` 結果相同。接著 `ommd logs <id>` 可用；`ommd stop <id>` 後再 purge → 兩個檔案都刪除。
- AC-069-16（背景工作的邊界）：各建一筆假紀錄 → `log_path` 指到目錄外的檔案：該檔內容不變，路徑列在輸出，紀錄檔刪除。`<id>.log` 是指向外部檔案的符號連結：連結刪除，目標不變。狀態為執行中而 PID 已不存在：刪除。沒有 `cwd`、無效 JSON、只有 `.log`：`purge <path> -y` 保留並列出數量，`--all -y` 刪除。目錄內的 `notes.txt`：都保留。
- AC-069-17（ommd 的專案條目）：`~/.ommd.json` 有 `app`、`app/sub`、`app-2` 三個條目與一個自訂鍵，`trusted-folders` 有這三個路徑、`app` 的上層目錄與一行註解。`purge app -y` → 兩個檔案都只少了 `app`，其餘內容不變；`~/.ommd.json` 有備份且權限不比原檔寬，`trusted-folders` 權限為 0600。`~/.ommd.json` 內容為 `{ bad` → 結束碼非零，兩個檔案、會話檔與背景工作檔都沒有變動。
- AC-069-18（工具輸出存檔）：會話 A 有 `tool-results/` 存檔，另有指向外部檔案的符號連結；`purge <A 專案> -y` → 存檔與連結刪除，外部檔案不變，其他專案會話的存檔不變。需 SA-314 先合入。

# 相依
- REQ-062-background-session-commands（FR-069-15 的紀錄與 `stop`）、REQ-292（`trusted-folders`）、REQ-294 FR-294-07（`tool-results`）。
- REQ-176-session-retention（會話檔的刪除順序與檔名格式）、REQ-197-scratchpad（FR-069-13）。
- REQ-010-session-resume（transcripts 的產生端，purge 的刪除對象）。
- REQ-011-config-layers（`~/.claude.json` 的定位與層級模型）。
- 檔案歷史（file history）由 REQ-009-context-compaction／shadow git 機制產生。

# 建議里程碑
M2 — 資料清除屬於隱私/合規面，應在正式對外發佈前完成；可與 doctor 命令同批交付。

# 開放問題
- 是否需要支援遠端（如雲端同步的會話）清除，或僅限本機？（本 REQ 範圍僅本機。）
- 刪除後是否需留下稽核記錄（例如 `~/.claude/purged.log`），或刻意完全無痕？
- `~/.claude.json` 備份的保留策略（保留幾份、保留多久）？→ 交 Lead 決定，見 FR-069-11。
- OQ-1【已裁決，PM 2026-12-23】：`~/.claude.json` 無效時整個命令停止，什麼都不刪（照 CC）。（FR-069-10、NFR-069-03 已落地）
- OQ-2【已裁決，PM 2026-12-23】：計畫檔隨會話刪除；`plansDirectory` 指定的目錄、`checkpoints/` 與貼上快取不刪，但須在輸出說明。（FR-069-14 已落地）

# 變更紀錄
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 3、11 項）新增 FR-069-08～13、AC-069-06～12、OQ-1、OQ-2 與 CC 2.1.356 實測。執行中的會話照 CC 一併刪除。
- 2026-12-23：PM 採用（78b610c0a），FR-069-12 (d)(e) 自訂值核准；OQ-1、OQ-2 改為已裁決，修訂 FR-069-10、NFR-069-03、AC-069-08，新增 FR-069-14、AC-069-13。
- 2026-12-23：依 PM 裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-344-spec-sa.md）新增 FR-069-15～18、AC-069-14～18 與 CC 2.1.357 實測，FR-069-14 (c) 補 insights 使用資料。CC 的 purge 不處理背景工作的紀錄，執行中的工作依 PM 預設保留並提示 `ommd stop`；另補 `~/.ommd.json`、`trusted-folders`、`tool-results` 三個漏項（SA）。
- 2026-12-30：依 lead Claude Code 2.1.358 實測（cc_purge.out、cc_purge2.out）修訂 FR-069-06 與 AC-069-05，新增 AC-069-19：專案目錄已不存在時仍以原路徑清除 project entry 與 transcripts，不因此報錯；只有找不到 project data 才以結束碼 1 結束。
- 2026-12-31（sa，回覆 SA-069 的本意）：FR-069-06 的「找不到任何 project data 才以結束碼 1」包含路徑存在但沒有資料、路徑不存在兩種，訊息相同。CC 2.1.358 實測：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-069b/out/cc-2.1.358.txt`。ommd 現況不符：`commands/purge.rs:162-168` 對不存在的路徑印 `path does not exist`，對存在但無資料的目錄印 `No purgeable data found` 並以 0 結束。例外：只有執行中的背景工作被保留時（FR-069 的 ommd 自訂）維持不影響結束碼。
- 2027-01-01（sa）：上述「No … project data found」訊息 CC 2.1.358 印在 stderr，stdout 為空（`sa-tmp/sa-069b/out/cc-streams.txt`）；ommd 照做。AC-069-05 一併核對串流。
- 2027-01-01（sa，D-376）：新增自動記憶的 CC 2.1.358 實測、FR-069-19～23、AC-069-20～25。
