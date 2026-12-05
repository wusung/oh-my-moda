# 功能說明

ommd 會把每個持久化 session 永久留在磁碟上，永不刪除：

- 記錄檔：`$OMD_SESSIONS_DIR`（預設 `~/.moda/sessions`）下的 `<uuid>.json`（`SessionRecord`：id／created_unix／last_used_unix／runs／pr／name／cwd）
- 逐則訊息逐字稿：同目錄 `<uuid>.messages.jsonl`
- 目前程式碼中**沒有任何刪除路徑**（無 `delete`／`cleanup`／`prune`／`expire`）；`list_sessions()` 亦不做年齡過濾

session 逐字稿含完整對話內容（使用者 prompt、檔案內容、工具輸出），長期累積同時是儲存膨脹與隱私暴露面（殘留在已不再使用的 session 中的程式碼與機密）。Claude Code 以 `cleanupPeriodDays` 設定保留天數，預設 30 天，由背景 sweep 靜默刪除；ommd 完全沒有對應機制。

本 REQ 規格化：settings 新增 `cleanupPeriodDays`（整數天數、預設 30、最小 1），啟動時（含 `-p` headless）以 best-effort 背景 sweep 刪除超期的 session 檔案，不動進行中／新 session，任何失敗皆不影響啟動。

ommd 現況（2026-12-05 實測）：

- `crates/oh-my-moda-cli/src/session.rs`：`SessionStore::default_dir()`（`$OMD_SESSIONS_DIR` 覆寫，否則 `~/.moda/sessions`）、`record_path(id)`＝`<uuid>.json`、`messages_path(id)`＝`<uuid>.messages.jsonl`；`list_sessions()` 僅排序不過濾；無任何刪除函式。
- `--no-session-persistence`（REQ-057 已實作）只停止「本次」寫檔，不清理歷史檔案。
- 背景 session（`crate::session::SessionManager`，in-memory `BackgroundSession`＋worktree）不落盤 session 資料，不受本 REQ 影響。
- settings：`cleanupPeriodDays` 為未知鍵，會被靜默丟棄（無 `deny_unknown_fields`）。

# Claude Code 行為（來源）

來源（settings 參考，`cleanupPeriodDays` 條目），逐字原文：

> cleanupPeriodDays — Set how many days Claude Code keeps session transcripts and other application data before deleting them. Claude Code runs the deletion as a background sweep after a session starts, as long as it can safely determine the retention period. The sweep deletes transcripts without showing a message, so a session you haven't used for longer than the retention period no longer appears in the /resume picker. By default, Claude Code keeps transcripts of sessions you started or most recently continued in Claude Desktop or Cowork past this period, even if you set this key yourself. This period still applies to them in some cases, such as under the HIPAA configuration. Before v2.1.248, Claude Code deleted them after this period.
>
> Scope: Any file
>
> Type: number of days, a whole number, minimum 1
>
> Default: 30
>
> settings.json
> { "cleanupPeriodDays": 20 }
>
> Setting 0 fails validation, so pick a large value such as 3650 for long retention. To stop Claude Code from writing transcripts at all, see Plaintext storage.

【來源: https://code.claude.com/docs/en/settings（settings reference → cleanupPeriodDays，2026-12-05 讀取）】

同頁另有 `desktopSessionCleanupPeriodDays`（僅 Claude Desktop 會話逐字稿的保留天數、v2.1.248+）——**不在本 REQ 範圍**（ommd 無 Claude Desktop 概念）。

# 使用者故事

作為在共用機器／受控環境長期使用 ommd 的開發者或管理者，我希望 session 逐字稿有明確、可設定的保留期限，預設 30 天自動清除，而不是在 `~/.moda/sessions` 無限累積含有我專案程式碼與對話內容的檔案；同時 sweep 不得影響啟動速度、不得誤刪剛使用中的 session、也不得因單一損壞檔案而中止。

# 功能需求 (FR)

- FR-176-01（鍵與型別）：ommd settings 頂層新增 `cleanupPeriodDays`（integer，≥1）。型別非整數（字串、浮點、布林）或值 < 1（含 0）→ settings 載入期驗證失敗，錯誤訊息必含鍵名 `cleanupPeriodDays` 與實際值（對齊 CC「0 fails validation」；PM 2026-12-05 OQ-1 裁決：**fail-closed**，非警告＋忽略）。
- FR-176-02（預設）：未設定 → 保留 30 天（對齊 CC 預設；PM 2026-12-05 OQ-2 裁決：**維持預設 30 天，不採 opt-in**）。顯式大值（如 3650）＝長期保留；無「永不清除」特值，對齊 CC（"pick a large value such as 3650"）。
- FR-176-03（sweep 時機）：每次 ommd 進程啟動時於背景執行一次（含 `-p`／headless、`--no-session-persistence` 模式亦執行——刪除的是「舊檔」，與本次是否落盤無關；`OMD_SESSIONS_DIR` 指向的目錄若不存在則直接返回）。sweep 不序列化在任何使用者可見路徑上；啟動不得等待 sweep。
- FR-176-04（判定依據）：對每個 `<uuid>.json` 讀取 `last_used_unix`；缺欄位或解析失敗 → 視為不可判定 → **不刪**（保守）。年齡定義：`now_unix − last_used_unix`（`created_unix` 僅在 `last_used_unix` 缺失且 record 可解析時作備援；兩者皆不可讀者同樣不刪）。為避免 O(N) 全量讀檔可先以檔案 mtime 粗篩（mtime 年齡 ≤ 保留期則跳過），但最終刪除決定必須以 record 內欄位為準。
- FR-176-05（刪除對象）：(a) 超期 session 的 `<uuid>.json` 與 `<uuid>.messages.jsonl`；(b) **孤兒逐字稿**：`<uuid>.messages.jsonl` 無對應 `<uuid>.json` 且 mtime 年齡 > 保留期 → 刪；(c) `<uuid>.json` 無對應 messages（從未寫入逐字稿）→ 超期則刪 record 即可。刪除順序：先 `messages.jsonl` 後 `.json`（順序顛倒會製造 (b) 的孤兒）；中途失敗由下次 sweep 冪等補完。
- FR-176-06（靜默與失敗）：sweep 全程 best-effort：任何單一檔案失敗 → 跳過該檔、繼續其餘；任何階段不可中止啟動。預設無輸出；僅 `--debug` 啟用時輸出一行統計（候選數、刪除數、略過數、錯誤數）。不向 stdout 輸出任何內容（`--output-format json` 不可污染）。刪除失敗不改變 exit code。
- FR-176-07（進行中 session 保護）：sweep 只刪除 `last_used_unix` 年齡超過保留期的 record。剛被 `load_existing()` 更新（`last_used_unix`=now）的 session 必然不在刪除範圍。並發 sweep（兩個 ommd 同時啟動）：刪除採 unlink 語意、容忍 NotFound；不做 advisory lock。
- FR-176-08（與 `/resume`、`--continue`、`--resume` 的互動）：被 sweep 刪除的 session 自然不出現在 `--resume` picker／`--continue` 解析／`list_sessions()` 結果中（與 CC 一致）；無需額外標記。
- FR-176-09（範圍界線）：本 REQ 不涵蓋（a）背景 session／worktree 清理（不同儲存面，另案）；（b）`secure erase`（不保證磁碟層覆寫，沿用 unlink；PM 2026-12-05 OQ-3 裁決：unlink 即可）；（c）Desktop 專屬 `desktopSessionCleanupPeriodDays`（ommd 無此面）；（d）訊息層 redaction（與保留期無關）。
- FR-176-10（settings 一致性）：`cleanupPeriodDays` 為 Any file 鍵（CC Scope: Any file），不升格為 managed-only；managed 可設以宣告組織保留政策。值為整數微 schema 驗證；經 `section!` 載入路徑（而非靜默丟棄）。
- FR-176-11（向後相容）：未設鍵的使用者獲得預設 30 天保留（行為變更，見 OQ-2；README／CHANGELOG 需註明）；`--no-session-persistence` 行為不變；`OMD_SESSIONS_DIR` 行為不變。
- FR-176-12（plan 檔清理，REQ-203 OQ-5 裁決 2026-12-06）：`plansDirectory`（預設 `~/.moda/plans`；settings `permissions.plansDirectory` 可覆寫，使用者自訂路徑亦適用——ommd 建立的檔案不因路徑自訂而豁免）下、檔名符合 `<session-id>-<seq>.md` 的 plan 檔，mtime 年齡超過保留期（同 `cleanupPeriodDays`）者一併刪除；無對應 session record 者同樣適用。刪除順序與失敗語意同 FR-176-05／FR-176-06。

# 非功能需求
- NFR-176-01：sweep 對 10,000 個 record 應於 < 1s 完成（先 mtime 粗篩＋僅讀候選檔）；不阻塞事件迴圈（背景執行或單次短臨界區）。
- NFR-176-02：零新增依賴（純 std::fs）。
- NFR-176-03：sweep 不讀寫任何檔案內容超過判定所需（record 僅解析三個數字欄位所需最小結構）。
- NFR-176-04：結果與執行順序無關（冪等）。

# 驗收條件（可測試）
- AC-176-01：設 `cleanupPeriodDays: 1`；手工放入一個 `last_used_unix` 為 40 天前的 `<id>.json`＋同名 `.messages.jsonl` → 啟動 ommd → 兩檔皆被刪除。
- AC-176-02：同次啟動中，`last_used_unix` 為 12 小時前的 session 兩檔皆保留。
- AC-176-03：`cleanupPeriodDays: 0` → 啟動失敗，stderr 含 `cleanupPeriodDays` 與 `0`。
- AC-176-04：`cleanupPeriodDays: "30"`（字串）→ 啟動失敗，stderr 含鍵名。
- AC-176-05：`<uuid>.messages.jsonl` 存在、`<uuid>.json` 不存在、mtime 40 天 → 啟動後 messages 檔被刪。
- AC-176-06：`<uuid>.json` 損壞（非 JSON）且 mtime 很新 → 不刪；mtime 很舊且整檔不可解析 → 不刪（保守）。
- AC-176-07：目錄不存在（首次執行）→ 正常啟動、無輸出、exit 0。
- AC-176-08：兩個 ommd 同時啟動（雙 sweep）→ 無 panic、exit 皆 0、檔案最終一致（任一檔不殘留重複寫入）。
- AC-176-09：`--debug` 啟動 → stderr 一行 sweep 統計；非 debug → 零輸出；`--output-format json` stdout 無污染。
- AC-176-10：未設鍵（全新 HOME）→ 預設 30 天行為；35 天前的 session 被刪、29 天前的保留。
- AC-176-11：`--no-session-persistence` 啟動仍執行 sweep（刪舊檔）。
- AC-176-12：`/resume` picker 不列出已被 sweep 刪除的 session。
AC-176-13：設 cleanupPeriodDays: 1；放入一個 mtime 40 天前的 plan 檔（<session-id>-<seq>.md）＋同目錄較新 plan 檔 → 啟動 ommd → 舊 plan 檔被刪除，新 plan 檔保留；唯讀 plansDirectory 不影響啟動。

# 開放問題（2026-12-05 PM 裁決，見手頭 PM 裁決訊息；SA-176 登錄 backlog commit 1818fd5）
- OQ-1【已裁決】：**fail-closed**——settings 載入期驗證失敗即進程退出，錯誤訊息含 `cleanupPeriodDays` 與實際值（FR-176-01 已落地）。
- OQ-2【已裁決】：**維持預設 30 天**，不採 opt-in。實作時 README／CHANGELOG 須註明行為變更（既有 session 將在預設 30 天後被清除）。（FR-176-02、FR-176-11 已落地）
- OQ-3【已裁決】：不做 secure erase；sweep 以 unlink 實作即可（FR-176-05／FR-176-09 已如此規格化）。
- OQ-4【已裁決】：接受最終一致性——超期 `.messages.jsonl` 若因刪除順序殘留，由下次 sweep 的孤兒規則（FR-176-05(b)）清除。
- OQ-5【已裁決】：接受——`created_unix` 備援（`last_used_unix` 缺失時）；兩者皆缺（理論上不可能）→ 不刪。

# 相依
- REQ-010-session-resume.md（session 持久化與 `--resume`／picker）
- REQ-057-no-session-persistence.md（不落盤模式；本 REQ 與其正交）
- REQ-011-config-layers.md（settings 載入；`cleanupPeriodDays` 需為已知鍵）
- REQ-016-debug.md（`--debug` 輸出 sweep 統計）

# 相關但不在本 REQ 範圍
- 背景 session（`SessionManager`）與 worktree 清理
- `desktopSessionCleanupPeriodDays`（Claude Desktop 專屬）
- 訊息內容 redaction、加密、或 `secure erase`
- session 壓縮／歸檔（刪除前匯出）
- `/resume` picker 排序或搜尋變更

# 建議里程碑
**M3（PM 裁決 2026-12-05）**。理由：CC 對齊項、純新增；預設 30 天為行為變更，README／CHANGELOG 須註明（PM OQ-2 裁決維持 30 天）；依賴 REQ-010／REQ-011 已落地。不插 M2 佇列；排程時點由 Lead 決定。**裁決僅定里程碑與 OQ，不構成實作授權**；未經 Lead 排程不得派工。

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference「cleanupPeriodDays」條目（2026-12-05 讀取）；ommd 現況：`SessionStore`（`crates/oh-my-moda-cli/src/session.rs`）無任何刪除路徑，`--no-session-persistence` 僅停止寫入，`OMD_SESSIONS_DIR` 可覆寫目錄）。
- 2026-12-05：落地 PM 裁決（backlog commit 1818fd5；PM 2026-12-05 訊息）：OQ-1～OQ-5 全數裁決（fail-closed、維持預設 30 天、unlink 即可、最終一致性接受、created_unix 備援接受）；里程碑 M3（PM 裁決，不插 M2）。
- 2026-12-06：新增 FR-176-12（plan 檔清理）：依 REQ-203 OQ-5 裁決（Lead，2026-12-06），`plansDirectory` 下 `<session-id>-<seq>.md` 納入同一保留期 sweep；明文化命名格式與自訂 plansDirectory 亦適用。
