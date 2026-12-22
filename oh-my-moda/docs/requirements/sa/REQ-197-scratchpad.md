# 會話暫存目錄（scratchpad directory）

# 功能說明
Claude Code 為每個 session 建立一個專屬暫存目錄，供模型放置中間產物（中間結果、輔助腳本、草稿），讀寫**不需權限提示**。ommd 目前沒有等價機制：模型只能把臨時檔寫進專案工作樹（汙染 git status、觸發權限提示）或系統 `/tmp`（無 session 綁定、無生命週期、多使用者共享風險）。

【來源：Claude Code `.claude` 目錄文件（Session scratchpad directory 節；2026-12-05 讀取）】https://code.claude.com/docs/en/claude-directory.md

CC 規格（逐條對照基準）：
1. 路徑：macOS `/private/tmp/claude-<uid>/<project>/<session-id>/scratchpad/`；Linux `/tmp/claude-<uid>/<project>/<session-id>/scratchpad/`（`$TMPDIR` 有設則以 `$TMPDIR` 為根）；Windows `%TEMP%\claude\<project>\<session-id>\scratchpad\`。
2. `<project>` ＝ 工作目錄路徑中所有非 `[A-Za-z0-9]` 字元替換為 `-`（例：`/Users/you/my-project` → `-Users-you-my-project`）；Windows 則為該字串的 16 字元 hash。
3. `CLAUDE_CODE_TMPDIR` 可將整棵 `claude-<uid>` 樹移到其他根目錄。
4. 用途：模型的暫存區；CC 指示模型優先使用它而非 `/tmp`；可建立、編輯、讀取其中的檔案，**不觸發權限提示**。
5. 生命週期：與該 session 的 transcript 同壽命——retention sweep 刪除 transcript 時一併刪除；OS 自身的 `/tmp` 清理可能更早刪除（不視為 bug）；要長期保留的產物必須請模型搬進專案。
6. 無 scratchpad 的條件（CC 專屬）：未以 claude.ai 帳號登入（API key）、provider 非 Anthropic API（Bedrock／Vertex／Foundry）、或 `enableArtifact: false`。
7. Hooks：hook 的共通輸入 JSON 帶 `scratchpad_dir` 欄位，值為該 session 的 scratchpad 路徑。
8. `claude purge` **不**刪除 scratchpad；由 retention sweep 隨 transcript 一併刪除。

omd 對應設計（命名一律 `OMMD_*`，依 REQ-184 裁決；CC 的 `claude-*` 前綴改為 ommd 自有命名）：
- 根目錄：`OMMD_TMPDIR`（若設且非空）＞ Unix：`${TMPDIR:-/tmp}`；Windows：`%TEMP%`。
- Unix：`<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`，其中 `ommd-<uid>` 目錄權限 `0700`、屬該 uid；`<slug>` ＝ cwd 非 `[A-Za-z0-9]` 一律替換為 `-`。
- Windows：`<root>\ommd\<hash16>\<session-id>\scratchpad\`，`<hash16>` ＝ slug 字串之 SHA-256 前 16 個 hex 字元（CC 未公開其 hash 演算法，ommd 自訂；OQ-4 已由 PM 2026-12-05 裁決接受）。
- `<session-id>` ＝ ommd session UUID（與 `~/.moda/sessions/<id>.messages.jsonl` 同名）。
- ommd 無 CC 的 claude.ai／provider 閘門（無對應概念），**所有 session 一律提供 scratchpad**（無閘門；plan 模式行為見 FR-197-02／OQ-1）。
- ommd 為純文字 CLI、無 artifact 功能，不設 `enableArtifact` 類開關。

# 使用者故事
身為 ommd 使用者，我希望模型把中間產物（草稿、分析腳本、暫存輸出）寫進一個與專案隔離、會自動清理的 session 專屬目錄，這樣我的 git 工作樹不會被汙染、我也不必每次提示授權寫入 /tmp。

# 功能需求 (FR)

- **FR-197-01 建立與路徑導出**：session 啟動時立即建立 `<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`（Windows 為對應格式；Lead 2026-12-05 裁決，OQ-2）；`ommd-<uid>` 層以 `0700` 建立；已存在則沿用；建立失敗走 FR-197-08 降級，不中斷 session。
- **FR-197-02 權限整合**：scratchpad 路徑（含其子樹）之讀／寫／改**不觸發權限提示**；優先序：使用者 `deny` 規則 > scratchpad 豁免；scratchpad 外路徑照現行權限流程。**plan 模式：放行 scratchpad 寫入（PM 2026-12-05 裁決，OQ-1；deny 規則仍優先）**。scratchpad 路徑須納入 REQ-172（blockWritesOutsideWorkingDirectories）之豁免清單語意，避免兩規格互相否決（REQ-172 OQ-9、FR-172-09，PM 2026-12-23 裁決：兩個 block 鍵都豁免）。**豁免的邊界（2026-12-23，D-164）：**
  - (a) 只適用檔案工具的讀、寫、改（含 `fs` 工具）。**Bash 命令不豁免**，不論命令內容是否含 scratchpad 路徑，一律走現行權限流程。CC 文件只寫「create, edit, and read files in it without a permission prompt」，沒有提到 Bash。
  - (b) 以解析後的實際路徑判斷：`..`、符號連結、懸空連結都先解析（規則同 REQ-172 FR-172-14），結果在本會話 scratchpad 內才豁免；無法解析時不豁免。
  - (c) 只限本會話，不含其他會話的 scratchpad。
- **FR-197-03 system prompt 注入**：system prompt 組裝時（AGENTS.md 階層之後）注入一段說明，內容至少含：scratchpad 絕對路徑、應優先用它而非 `/tmp`、此處檔案會隨 session 資料一起被清除、交付物須寫回專案。`--append-system-prompt` 之外的既有旗標不受影響。**bare 模式（`--bare`／最小 prompt）：不注入說明段——bare＝零額外注入（Lead 2026-12-05 裁決，OQ-3）；但 bare 僅管 prompt，機制照常**（**2026-12-20 註**：「bare 範圍」改以 REQ-021 為準（PM 裁決 REQ-021 OQ-4，cd7d4f53c）——bare 停用所有非 managed hooks，所以 hook `scratchpad_dir` 欄位在 bare 下不會被使用；scratchpad 目錄、權限豁免、`OMMD_SCRATCHPAD_DIR` 機制維持）：目錄照常建立、FR-197-02 權限豁免照常、`OMMD_SCRATCHPAD_DIR` 照常注入 Bash 子程序環境、hook `scratchpad_dir` 欄位照常帶。非 bare（預設與 `-p`）一律注入。
- **FR-197-04 生命週期**：scratchpad 與 session transcript 同壽命（PM 2026-12-05 裁決，OQ-5：本 REQ 僅規定同壽命語義，**不自帶刪除實作**）——session 正常結束**不**刪除；`ommd` 的 session 清除路徑（REQ-176 retention sweep）刪除會話紀錄時，須一併刪除對應的 `<session-id>` 目錄，刪除時不跟隨符號連結。**`ommd purge` 不刪除 scratchpad（2026-12-23 定案，照 CC）**：文件寫明「the retention sweep deletes the scratchpad when it deletes the transcript, and `claude purge` doesn't touch the temp directory」【來源: https://code.claude.com/docs/en/claude-directory（2026-12-23 讀取）】。purge 先刪掉會話紀錄後，保留期清理必須仍能清除留下的 scratchpad：沒有對應會話紀錄、且最後修改時間超過 `cleanupPeriodDays` 的 `<session-id>` 目錄一併刪除。OS 層 `/tmp` 清理導致的提前消失為已知限制，寫入文件，不視為缺陷。
- **FR-197-05 根目錄覆寫**：`OMMD_TMPDIR` 非空時作為根目錄（類比 CC `CLAUDE_CODE_TMPDIR`）；設為不可寫目錄 → FR-197-08 降級。
- **FR-197-06 Hooks 與子程序**：
  (a) PreToolUse／Stop hook 的 stdin JSON 共通欄位加入 `"scratchpad_dir": "<絕對路徑>"`（對齊 CC common input 欄位，OQ-6 已由 Lead 2026-12-05 裁決：Stop 一併帶；ommd hooks 現行格式見 `crates/oh-my-moda-hooks/src/hook.rs`，僅新增欄位、不改既有欄位）；
  (b) Bash 工具及子程序環境注入 `OMMD_SCRATCHPAD_DIR=<同路徑>`。
- **FR-197-07 可觀測**：`OMMD_DEBUG` 啟用時 debug log 印出 scratchpad 路徑；若 `/status`（或等效診斷輸出）存在且列出 session 資訊，須一併列出該路徑。
- **FR-197-08 失敗降級**：任何一步失敗（根目錄不可寫、路徑已存在且為 symlink、路徑過長、slug 失敗）→ stderr 印一次警告、本 session 停用 scratchpad（system prompt 不注入、hooks 不帶該欄位、權限豁免不生效），session 照常進行；不得 panic、不得中止。
- **FR-197-09 安全**：建立 `ommd-<uid>` 時若已存在且屬主非本人或非目錄 → 拒用該樹（FR-197-08 降級）；建立 scratchpad 前不跟隨 symlink（`O_NOFOLLOW` 語意或建立後 `fstat` 驗證型別與屬主）；不在 scratchpad 樹內建立其他使用者可寫的子目錄。
- **FR-197-10 文件**：`--help`／使用者文件說明路徑規則、`OMMD_TMPDIR`、生命週期（隨 session 清除）與「交付物請寫回專案」；**須註明 bare 模式下模型不會自動知道 scratchpad 路徑**（需時由操作者以自己的 prompt 告知，或由子程序環境 `OMMD_SCRATCHPAD_DIR` 自行取用）。

# 非功能需求
- NFR-197-01：不引入新網路依賴、不改 session 檔（`~/.moda/sessions/`）格式、不改既有權限規則語法。
- NFR-197-02：目錄建立與路徑導出為純本機操作，應附加 < 10ms；不影響啟動可感知速度。
- NFR-197-03：scratchpad 內容不進入 git（位於 cwd 之外）；不得將 scratchpad 內容寫入 transcript 之外的通道；不記錄至遥測（ommd 目前無遙測，未來亦排除）。
- NFR-197-04：Windows／macOS／Linux 皆須可用；Windows 不依賴 uid，改用 hash 方案（FR 路徑規則）。

# 非目標（本 REQ 不做）
- 不實作 CC 的 `enableArtifact`／claude.ai 登入等閘門（ommd 無此概念）。
- 不實作 `.worktreeinclude`、worktree 複製（另案）。
- 不保證 scratchpad 內容可跨 session 存活（明確不保證、不提供備份／同步／列舉 UI）。
- 不變更 plan mode、權限模式的既有語義（除 FR-197-02 明定的豁免）。
- 不處理 CC 的 `/tmp` 自動清理策略（文件化即可）。
- 不擴充 hook 事件種類；僅在既有 PreToolUse／Stop 的共通 JSON 加欄位。

# 驗收條件（可測試）

- **AC-197-01**：Linux 下（`TMPDIR` 未設）啟動互動 session，存在 `/tmp/ommd-<uid>/<slug>/<session-id>/scratchpad/`；`stat -c %a` 為 `700`；`<session-id>` 與 `~/.moda/sessions/<id>.messages.jsonl` 的 `<id>` 一致。
- **AC-197-02**：同一 cwd 連續兩個 session → `<session-id>` 不同、互不覆蓋；不同 cwd 啟動 → `<slug>` 不同（非英數字元已替換為 `-`）。
- **AC-197-03**：`OMMD_TMPDIR=/path/to/custom ommd …` → scratchpad 樹建立於該目錄下；`OMMD_TMPDIR=/nonexistent-ro …`（不可寫）→ 啟動正常、stderr 出現一次警告、無 panic、session 可用。
- **AC-197-04**：以 fake model script（既有測試基建）驅動：模型對 scratchpad 內路徑呼叫 Write/Edit → 不出現權限提示；同輸入把路徑換成 cwd 外之非 scratchpad 路徑 → 依現行權限行為提示或拒絕。以下也都不豁免（互動詢問、`-p` 拒絕，外部檔不變）：Bash `<scratchpad>/x; touch <外部檔>`；write `<scratchpad>/../../x`；scratchpad 內指向外部的連結與懸空連結；另一個會話的 scratchpad。
- **AC-197-05**：以假 hook（印出 stdin 的 shell script）掛 PreToolUse：stdin JSON 含 `"scratchpad_dir":"/…/scratchpad"` 且路徑存在；Bash 工具子程序內 `echo $OMMD_SCRATCHPAD_DIR` 輸出同一路徑。
- **AC-197-06**：互動 session 正常退出後 scratchpad 目錄仍存在；手動刪除對應 session 資料後（以 REQ-176 保留期清理觸發），scratchpad 一併消失；單純刪除 transcript 檔不誤刪其他 session 的 scratchpad。`ommd purge <專案> -y` 後 scratchpad 仍在；把它的修改時間改為超過保留期再觸發清理 → 刪除。
- **AC-197-07**：預先以其他 uid 或手工建立 `<root>/ommd-<uid>` 為 symlink → ommd 警告且不跟隨、不使用該樹、session 繼續（scratchpad 停用）。
- **AC-197-08**：`OMMD_DEBUG=1` 啟動輸出含 scratchpad 絕對路徑；互動 session 的 system prompt（以 debug 傾印或等效方式）含該路徑與「勿放交付物」語意；`--append-system-prompt` 與之並存。
- **AC-197-09**：`ommd --help`（或文件）可找到 `OMMD_TMPDIR` 與 scratchpad 生命週期說明。
- **AC-197-10**：Windows（如 CI 可用）：路徑為 `%TEMP%\ommd\<hash16>\<session-id>\scratchpad\`；無 uid 假設；測試以 temp `%TEMP%` 驗證。若無 Windows CI，本條改為實作報告附路徑單元測試（hash 穩定性、分隔符）。
- **AC-197-11**：bare 模式（`--bare`）啟動：session 照常建立 scratchpad、`OMMD_SCRATCHPAD_DIR` 照常注入 Bash 子程序環境、hook stdin 照帶 `scratchpad_dir`、system prompt **不含** scratchpad 說明段；bare 下以 debug 傾印確認無注入文字。

# 開放問題

- **OQ-1【PM】** plan 模式下 scratchpad 寫入是否放行？兩種立場：(a) 放行——scratchpad 不在專案區、無審查意義，且讓模型可暫存中間結果，與 CC「不提示」一致；(b) 不放行——plan 模式語義為「不寫任何檔」。**已裁決（2026-12-05，PM）：採 (a) 放行，deny 規則優先。**
- **OQ-2【Lead】** 建立時機：session 啟動時立即建立（建議，路徑穩定、實作簡單）vs 首次需要時（惰性）。**已裁決（2026-12-05，Lead）：採 session 啟動時立即建立**（路徑啟動時即確定、system prompt 注入路徑必定存在、FR-06 env 可即時注入；AC-01/02 可直接測；建立失敗仍走 FR-197-08 降級）。
- **OQ-3【Lead】** `--bare`／最小 prompt 模式是否注入 scratchpad 說明段？**已裁決（2026-12-05，Lead）：不注入——bare＝零額外注入；機制（目錄建立／權限豁免／`OMMD_SCRATCHPAD_DIR`／hook 欄位）照常生效，bare 只管 prompt 不管執行期功能；非 bare（預設與 `-p`）一律注入。**
- **OQ-4【PM】** Windows `<hash16>` 採「slug 之 SHA-256 前 16 hex」自訂方案（CC 未公開演算法、無可相容目標）——確認可接受。**已裁決（2026-12-05，PM）：接受。**
- **OQ-5【PM】** 生命週期綁定落地方式：建議 REQ-197 只規定「與 session 資料同壽命」，實際刪除邏輯隨 REQ-069（purge）／REQ-176（retention sweep）實作；或 PM 裁決在本 REQ 內一併交付一個獨立清理路徑（如啟動時順便清掉已無對應 session 的 scratchpad）。**已裁決（2026-12-05，PM）：本 REQ 只規定同壽命語義；刪除實作繫於 REQ-069／REQ-176，本 REQ 不另交付清理路徑。** 2026-12-23 修正：照 CC，purge 不刪，只由 REQ-176 清理（FR-197-04）。
- **OQ-6【Lead】** `scratchpad_dir` 是否同時注入 Stop hook 的 stdin JSON（對齊 CC common fields）？**已裁決（2026-12-05，Lead）：是**（與 PreToolUse 對齊；Stop 是 session 收尾唯一 hook 點、可能需要該路徑；同一路徑同一 struct，零額外成本；兩 hook 欄位形狀一致）。

# 相依
- REQ-184（`OMMD_*` 命名，已裁決）：本 REQ 環境變數（`OMMD_TMPDIR`、`OMMD_SCRATCHPAD_DIR`、`OMMD_DEBUG`）均沿用新前綴；可與 SA-184 並行，若先落地仍用新前綴（不依賴舊名後備）。
- REQ-172（write-outside-working-directories 阻擋）：scratchpad 須列為豁免路徑；落地順序不限，但兩者測試須互不矛盾。
- REQ-176（retention，`cleanupPeriodDays`）：生命週期整合點（FR-197-04）。REQ-069（purge）不刪除 scratchpad（FR-069-13）。
- REQ-196（`--max-turns`／wrap-up）：無依賴。
- D-019：無關。

# 建議里程碑
M3（依賴 REQ-184 命名落地後較順；體量約一個 SWE 任務）。最終里程碑由 PM 裁決。

# Parity 附錄（Claude Code vs ommd，本 REQ 落地後）

| 維度 | Claude Code | ommd（落地後） |
|---|---|---|
| 目錄用途 | 模型暫存（中間產物、腳本、草稿），優先於 /tmp | 同 |
| 讀寫權限 | 不觸發權限提示 | 不觸發（deny 仍優先；plan 放行，PM 2026-12-05，OQ-1） |
| Linux 路徑 | `/tmp/claude-<uid>/<project>/<sid>/scratchpad/`（`$TMPDIR` 可覆寫根） | `<tmproot>/ommd-<uid>/<slug>/<sid>/scratchpad/`，`OMMD_TMPDIR` 覆寫根 |
| macOS 路徑 | `/private/tmp/claude-<uid>/...` | 同 Linux 規則（`TMPDIR` 通常為 per-user 私有，直接沿用） |
| Windows 路徑 | `%TEMP%\claude\<hash>\<sid>\scratchpad\` | `%TEMP%\ommd\<hash16>\<sid>\scratchpad\`（hash 自訂，OQ-4 已裁決接受） |
| project slug | 非 `[A-Za-z0-9]`→`-` | 同 |
| 生命週期 | 隨 transcript 被 retention sweep 一併刪除；OS 清理可能更早 | 同（由 REQ-176 清理） |
| 根目錄覆寫 | `CLAUDE_CODE_TMPDIR` | `OMMD_TMPDIR` |
| 帳號閘門 | claude.ai 登入且非 Bedrock/Vertex/Foundry 且 `enableArtifact≠false` | 無閘門（ommd 無對應概念，一律提供） |
| Hook 欄位 | 共通 stdin 帶 `scratchpad_dir` | 同（PreToolUse／Stop）＋子程序 env `OMMD_SCRATCHPAD_DIR` |
| purge 行為 | `claude purge` 不刪；sweep 隨 transcript 刪 | 同（purge 不刪；REQ-176 清理時刪除） |
| 存取模型交付物 | 應搬回專案 | 同（system prompt 說明） |

# 變更紀錄
- 2026-12-05：初版（SA-197；依 CC claude-directory.md「Session scratchpad directory」節，2026-12-05 讀取；對照 ommd 現況：無 scratchpad、hooks 無該欄位、`/tmp` 僅測試使用）。
- 2026-12-05：PM 裁決 OQ-1（plan 放行、deny 優先）、OQ-4（接受 SHA-256 前 16 hex）、OQ-5（本 REQ 僅規定同壽命語義，刪除繫於 REQ-069／REQ-176）；PM 登錄 backlog 為 SA-197（M3）。Lead 裁決 OQ-2（啟動即建立）、OQ-3（bare 不注入說明段、機制照常）、OQ-6（Stop hook 一併帶 `scratchpad_dir`）。OQ 全數裁決；FR/AC 同步修訂（新增 AC-197-11）。依據：handoff/LEAD-OQ-RULINGS-SA197-2026-12-05.md；PM 訊息 2026-12-05。
- 2026-12-20：FR-197-03 加註：bare 範圍改以 REQ-021 為準（PM 裁決 REQ-021 OQ-4，cd7d4f53c），scratchpad 機制維持（SA）。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 2 項）：FR-197-02 寫明豁免不含 Bash、以實際路徑判斷、只限本會話（D-164）；FR-197-04 定案 purge 不刪 scratchpad，並修正附錄、OQ-5、AC-197-04、AC-197-06。
