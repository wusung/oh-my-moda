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

# 使用者故事
作為開發者，我希望在離開或移交專案時能徹底刪除該專案在本機的 AI 工作紀錄（會話、任務、檔案歷史），以保護隱私並符合資料最小化原則。

# 功能需求 (FR)
- FR-069-01：系統必須實作 `claude purge [path]`，`path` 預設為當前工作目錄；刪除對象為：該專案的 transcripts、tasks、file history，以及 `~/.claude.json` 中該專案的項目條目。各類資料的位置與範圍見 FR-069-08～12。
- FR-069-02：系統必須實作 `--all`：刪除本機所有專案的上述資料；與 `[path]` 同時指定時必須報錯退出。
- FR-069-03：系統必須實作 `--dry-run`：輸出將刪除的項目清單（路徑與類別），不刪除任何檔案，不修改 `~/.claude.json`。
- FR-069-04：系統必須實作 `-i, --interactive`：逐項詢問（y/N），預設不刪除。
- FR-069-05：系統必須實作 `-y, --yes`：跳過所有確認；未給 `-y` 且非 `--dry-run` 時必須顯示摘要並要求確認，非互動環境下拒絕執行（不得靜默刪除）。
- FR-069-06：刪除前必須解析 `[path]` 為絕對路徑並正規化（符號連結、尾隨斜線），以確保比對到正確的專案條目；路徑不存在時報錯而非建立。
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
  - (c) `~/.moda/checkpoints/` 與貼上快取不刪；計畫與摘要須說明這些位置仍可能留有專案內容。

# 非功能需求 (NFR)
- NFR-069-01：本命令只刪除本機資料，絕不發起網路請求。
- NFR-069-02：刪除 `~/.claude.json` 時必須先備份（FR-069-11），失敗時還原，避免 JSON 損毀導致所有專案設定遺失。
- NFR-069-03：檔案刪除失敗（權限不足、被佔用）不得中斷其餘項目（只適用個別檔案刪除失敗；`~/.claude.json` 無效時依 FR-069-10 整個停止）；全部失敗項彙總於結尾報告，退出碼非零。
- NFR-069-04：`--dry-run` 輸出的項目清單必須與實際執行時將刪除的清單一致（同一程式路徑，僅跳過 unlink/write）。

# 驗收條件（可測試）
- AC-069-01：建立含假資料的測試專案後執行 `ommd purge <path> --dry-run`，輸出列出 transcripts/tasks/file history/`~/.claude.json` 項目，且 `~/.claude.json` 內容與執行前逐位元組一致。
- AC-069-02：執行 `ommd purge <path> -y` 後，該專案的 transcripts/tasks/file history 目錄不存在，`~/.claude.json` 不含該專案條目，其他專案條目不受影響。
- AC-069-03：`ommd purge --all --dry-run` 列出所有專案項目；實際 `--all -y` 後 `~/.claude.json` 不含任何專案條目。
- AC-069-04：非互動環境（stdin 非 TTY）執行 `ommd purge <path>`（無 -y/--dry-run）必須以非零退出且不刪除任何檔案。
- AC-069-05：`ommd purge /nonexistent -y` 以非零退出並輸出明確錯誤；`ommd purge --all <path> -y` 以非零退出並說明互斥。
- AC-069-06（其他鍵不變）：`~/.claude.json` 含 `mcpServers`、`numStartups`、一個自訂鍵與兩個專案。`purge <path> -y` 後，除該條目外解析結果與執行前相同；`--all -y` 後只有 `projects` 變成 `{}`。
- AC-069-07（專案檔案）：專案根目錄有使用者的 `tasks/main.yml`、`transcripts/x`、`file-history/x`：`--dry-run` 不列出，`-y` 與 `--all -y` 後內容不變。
- AC-069-08（無效 JSON）：`~/.claude.json` 內容為 `{ bad`、`[]`、`{"projects":[]}` 各測一次 → 結束碼非零，該檔逐位元組不變，stderr 含檔案路徑；該專案的 `~/.claude/projects/<key>/` 資料與 ommd 會話檔也都還在。
- AC-069-09（備份與寫入）：同一秒內對兩個專案各 purge 一次 → 有兩份備份，第一份內容等於最初的檔案。`~/.claude.json` 為符號連結且目標權限 0600 → 連結仍在，目標與備份的權限都是 0600。
- AC-069-10（ommd 會話）：以 `ommd -p` 在 `app`、`app/sub`、`app-2` 各建一個會話，再執行 `purge app -y` → 前兩個的紀錄檔與逐字稿都刪除，搜尋會話目錄找不到其提示內容；`app-2` 的兩個檔案逐位元組不變。
- AC-069-11（無法判定）：會話目錄放入沒有 `cwd` 的紀錄、無效 JSON 的紀錄、孤兒逐字稿與 `notes.txt`。`purge <path> -y` 後都還在，輸出列出保留數量；`--all -y` 後只剩 `notes.txt`。
- AC-069-12（執行中）：互動會話閒置時，從另一個終端 `purge <path> -y` → 結束碼 0，該會話的檔案已刪除，輸出含提醒。再於該會話送一則訊息 → 正常回覆，且重新產生含 `cwd` 的紀錄檔；再次 purge 可清除。
- AC-069-13（計畫檔）：`~/.moda/plans/` 有本專案會話 A 與另一專案會話 B 的計畫檔，`checkpoints/` 有一個檔案。`purge <A 專案> -y` 後只有 A 的計畫檔被刪除，輸出說明 checkpoints 與貼上快取未清除。改以 `plansDirectory` 指到專案內的目錄再測 → 該目錄的檔案都還在，輸出列出目錄位置。

# 相依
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
