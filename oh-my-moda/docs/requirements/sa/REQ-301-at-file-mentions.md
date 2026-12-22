# REQ-301：訊息中的 `@路徑` 引用檔案與目錄

**狀態：** 草稿（SA，2026-12-23），待 PM 採用。
**相關：** REQ-298（檔案路徑權限規則）、REQ-172（工作目錄外的讀取限制）、REQ-294（Read 上限）、REQ-285（互動輸入）、REQ-126（指令補全）、REQ-296（`-p` 斜線指令）、REQ-291（技能展開）。

# 功能描述
使用者在訊息中寫 `@src/main.rs`，ommd 就把檔案內容隨訊息送給模型，不必等模型自己讀取。互動模式輸入 `@` 時顯示檔案選單。

# 現況（ommd）
讀碼（2026-12-23）：`crates/` 內沒有任何處理訊息中 `@` 的程式；`@a.txt` 以純文字送出，模型要再呼叫 Read 才看得到內容。沒有檔案選單，也沒有 `respectGitignore`。既有 REQ 只有 REQ-298 提到權限規則適用 `@檔案`，沒有定義本功能。

# Claude Code 行為
**文件：**
- https://code.claude.com/docs/en/common-workflows 「Reference files and directories」：檔案不超過 Read 的 token 上限（預設 25,000）時附上內容；超過 256KB 的文字檔不附。目錄只附清單。檔案所在目錄與上層目錄的 `CLAUDE.md` 一併載入。可用相對或絕對路徑，一則訊息可引用多個。
- https://code.claude.com/docs/en/interactive-mode ：`@` 開啟路徑補全。
- https://code.claude.com/docs/en/settings-reference 「respectGitignore」：預設 `true`，`@` 選單不列出 `.gitignore` 排除的檔案；任何一層設定檔都可設定。
- https://code.claude.com/docs/en/permissions ：`Read(路徑)` deny 規則適用；被擋的檔案不在對話中留下任何內容。

**實測：** CC 2.1.356，2026-12-23，隔離 HOME、假金鑰、斷網、本機 stub，`-p`，預設權限模式。

| # | 訊息 | 附上的內容 |
|---|---|---|
| A1 | `see @a.txt end` | 兩段系統文字：`Called the Read tool with the following input: {"file_path":"<絕對路徑>"}` 與 `Result of calling the Read tool:` 加帶行號的內容；原訊息不變 |
| A2 | `@a.txt#L2-3`、`@a.txt#L2` | 只附第 2～3 行、第 2 行（`offset`、`limit`） |
| A3 | `@dir`、`@dir/` | 以 Bash `ls` 的形式附上名稱清單，沒有內容 |
| A4 | `@"sp ace.txt"` | 附上（雙引號支援空白） |
| A5 | `@./a.txt`、`@/絕對/a.txt`、`@~/h.txt`、`@../out/o.txt` | 都附上；工作目錄外也不詢問 |
| A6 | `@a.txt, and @tr.txt.` | 兩個都附上；結尾的逗號、句號不算路徑 |
| A7 | `@a.txt @a.txt` | 只附一次 |
| A8 | `x@a.txt`、`` `@a.txt` ``、`(@a.txt)` | 不附；`@` 前面必須是開頭或空白 |
| A9 | 不存在的檔案、二進位檔、340KB 的文字檔 | 不附，沒有任何訊息，結束碼 0 |
| A10 | `.gitignore` 排除的檔案 | 附上（只影響選單） |
| A11 | deny `Read(./sec.txt)` 後引用 `@sec.txt` | 不附，沒有任何訊息 |
| A12 | `blockReadsOutsideWorkingDirectories` 為 `true`，引用外部檔案與 `@a.txt` | 只附 `a.txt` |
| A13 | `@sub/z.txt`，`sub/` 有 `CLAUDE.md` | 檔案內容之後另附該 `CLAUDE.md` |
| A14 | 管線輸入：`echo "see @a.txt" \| claude -p`，以及 `-p look` 加管線內容含 `@a.txt` | 都附上 |
| A15 | `--input-format stream-json` 的使用者訊息 | 附上 |
| A16 | 技能本文或技能參數含 `@a.txt` | 附上 |

**未證實：** 超過 token 上限但小於 256KB 的檔案（stub 的計數固定為 1，沒有觸發）；圖片與 PDF；符號連結指向 deny 路徑。

# 功能需求（FR）
- **FR-301-01 語法**：`@` 在訊息開頭或空白之後才算引用。路徑到下一個空白為止，去掉結尾的 `,`、`.`、`;`、`:`、`!`、`?`（實測為 `,`、`.`，其餘為 ommd 自訂；去掉前的完整名稱存在時以完整名稱優先）。含空白的路徑用 `@"…"`。支援 `~/`、相對與絕對路徑；相對路徑以會話目前目錄為準。
- **FR-301-02 行範圍**：`#L<n>` 與 `#L<a>-<b>` 只附該範圍，行號為原檔行號。範圍無效時視為檔名的一部分。
- **FR-301-03 檔案**：以與 Read 工具相同的行號格式附上，並標明工具名稱與絕對路徑。使用者的原訊息一字不改。
- **FR-301-04 目錄**：附上該層名稱清單，依名稱排序（ommd 自訂），不遞迴、不附內容。超過 1,000 項時只列前 1,000 項並註明總數（ommd 自訂）。
- **FR-301-05 不附的情況**：不存在、二進位、超過 256KB、超過 Read 的 token 上限、沒有讀取權限。訊息照常送出，結束碼不變。互動模式另顯示一行說明原因（ommd 自訂；CC 沒有提示，使用者會誤以為已附上）；`-p` 只寫入 debug log。權限拒絕的說明不得透露檔案是否存在。
- **FR-301-06 權限**：引用視同使用者要求的 Read：不詢問，但 deny 規則（REQ-298）與 `blockReadsOutsideWorkingDirectories`（REQ-172）照常適用，並以解析符號連結後的實際路徑判斷。目錄清單排除被 deny 的名稱。ask 規則視為不附（ommd 自訂，CC 未測）。
- **FR-301-07 記憶檔**：附上檔案時，一併載入該檔所在目錄到會話目錄之間尚未載入的 `AGENTS.md`／`CLAUDE.md`，規則與 Read 相同。
- **FR-301-08 去重**：同一訊息引用同一檔案與範圍，只附一次。
- **FR-301-09 適用範圍**：互動輸入、`-p` 的參數與管線輸入、`stream-json` 使用者訊息、技能與自訂命令展開後的本文與參數。工具結果、模型輸出、hook 輸出不展開。
- **FR-301-10 會話**：附上的內容寫入會話，恢復後不重新讀檔。
- **FR-301-11 選單**：互動模式輸入 `@` 顯示檔案與目錄選單，隨輸入篩選；↑↓ 移動，Tab 或 Enter 插入，Esc 關閉。含空白的路徑插入時自動加雙引號。目錄插入後可繼續往下選。
- **FR-301-12 `respectGitignore`**：預設 `true`，選單不列出 `.gitignore` 排除的檔案；`false` 時列出。只影響選單，直接輸入的路徑照常附上（A10）。型別錯誤時使用預設值並警告。`.git/` 一律不列。

# 非功能需求（NFR）
- NFR-301-01：10 萬個檔案的 repo，選單在 200 毫秒內出現第一批結果，搜尋在背景進行，不阻塞輸入。
- NFR-301-02：只開啟一般檔案；FIFO、裝置檔與 socket 不讀取，不得卡住。

# 驗收條件（AC）
AC-301-01～10 用 `-p` 與本機 stub，檢查送出的請求。
- AC-301-01：`see @a.txt end` → 請求含 `a.txt` 全文與行號、絕對路徑；使用者文字仍為 `see @a.txt end`。
- AC-301-02：`@a.txt#L2-3` → 只含第 2、3 行，行號為 2、3。
- AC-301-03：`@dir` → 含目錄內名稱，不含檔案內容。
- AC-301-04：A4～A6 的每一種寫法各執行一次 → 都附上內容；A8 的三種寫法 → 都不附。
- AC-301-05：`@nofile.txt`、二進位檔、300KB 文字檔、FIFO → 都不附，5 秒內送出請求，結束碼 0。
- AC-301-06：deny `Read(./sec.txt)`，引用 `@sec.txt`、`@./sec.txt`、指向它的符號連結 → 請求都不含內容；引用所在目錄 → 清單不含 `sec.txt`。
- AC-301-07：`blockReadsOutsideWorkingDirectories: true`，`@../out/o.txt @a.txt` → 只有 `a.txt` 的內容。
- AC-301-08：`@sub/z.txt` 且 `sub/AGENTS.md` 存在 → 兩者都在請求中，`AGENTS.md` 只有一份。
- AC-301-09：管線輸入、`stream-json` 輸入、技能本文、技能參數各含 `@a.txt` → 都附上。工具結果含 `@a.txt` → 不附。
- AC-301-10：引用後修改檔案，`--continue` 再送一則訊息 → 歷史中仍是原內容。
- AC-301-11（pty）：輸入 `@sr` → 選單列出 `src/`；Tab 插入；Esc 關閉後文字保留。含空白的檔名插入為 `@"…"`。
- AC-301-12（pty）：`.gitignore` 排除的檔案不在選單；`respectGitignore: false` 後出現。
- AC-301-13（pty）：引用不存在的檔案 → 畫面有一行說明，訊息照常送出。

# 不做
- `@伺服器:資源` 引用 MCP 資源、`@` 提及其他會話或 agent、圖片與 PDF 引用。另行評估。

# 開放問題（OQ）
- **OQ-1（PM，安全）**：管線輸入是否展開。CC 會展開（A14），所以 `cat 外來.log | ommd -p "分析"` 中若有 ` @~/.ssh/config`，該檔會送給模型。SA 建議照 CC，因為產品原則以 CC 為準，且 deny 規則與工作目錄限制仍有效；並在使用文件說明。若 PM 偏向嚴格，可改為「管線內容只展開工作目錄內的檔案」，登記為刻意差異。

# 建議里程碑
開放線，P1，L。建議拆兩張：A＝FR-301-01～10（`-p` 與互動都有用，不依賴選單）；B＝FR-301-11～12，等 REQ-285、REQ-286 的輸入與選單元件完成後做。A 的權限判斷須在 REQ-298（D-148）之後，否則 deny 規則可用不同寫法繞過。

# 變更紀錄
- 2026-12-23：初版。來源：官方文件巡檢（README「待下輪查證」的 `respectGitignore`）與 CC 2.1.356 實測。
