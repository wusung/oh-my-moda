# 功能描述
會話恢復功能允許用戶透過 --continue、--resume 和 --bg/--background 選項繼續先前的對話或在背景中啟動會話，提供無縫的工作流程連續性和遠程會話管理。

本版（2026-12-07 Redo）補齊 PM 裁決的範圍：(1) session 歷史載入並注入模型的方式與上限（FR-010-07～FR-010-09、「歷史注入」節）；(2) `--continue` 語意（FR-010-10）；(3) `--resume` 語意（FR-010-11～FR-010-12）；(4) 與 SA-042（`--session-id`）的邊界（「邊界」節）；(5) AC 可測試化並涵蓋 `--print` 與互動兩路徑。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `-c, --continue`: 繼續當前目錄中最最近的對話
- `-r, --resume [value]`: 透過 session ID 或名稱恢復對話，或從列表中選擇（可選擇性地帶搜索詞）
- `--bg, --background`: 在背景中啟動會話並立即返回。打印 `claude attach`, `logs`, `stop` 和 `rm` 所使用的 ID；`claude agents` 列出它們。與 `--resume <session-id>` 一起使用時，在相同 ID 下繼續該會話的背景運行，或啟動副本並說明此情況【來源: claude --help】{: .claude-help}

實測（2026-12-05，ommd 0.1.4-rc.2）：
- `ommd --session-id b82d3fe1-994c-433f-b86a-5ccf5a83a413 --print "記住：代號是 PROBE-OMEGA-77"` → 輸出 `Session: b82d3fe1-994c-433f-b86a-5ccf5a83a413 (loaded)` ；模型回覆因模型端點錯誤而未取得。
- 同一 `--session-id b82d3fe1-994c-433f-b86a-5ccf5a83a413` 再 `--print "剛才讓你記住的代號是什麼？只回答代號。"` → 輸出 `Session: b82d3fe1-994c-433f-b86a-5ccf5a83a413 (loaded)` ；模型回覆因模型端點錯誤而未取得。
- `ommd --continue` → 輸出 `Note: no recent session to continue; starting a new session` 和 `ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print "<prompt>" for non-interactive output`
- `ommd --resume` → 輸出 `Error: --resume requires a session id or name in non-interactive mode (usage: --resume <id|name>)`

實測（2026-12-07，ommd 0.1.4-rc.2，deployed `3c27af4`）：
- `ommd --session-id <uuid> --print "記住：代號是 PROBE-OMEGA-77"` → 輸出 `Session: <uuid> (created)`；模型回覆「我記住了……（本次對話內有效）」。
- 同一 `--session-id <uuid>` 再 `--print "剛才讓你記住的代號是什麼？只回答代號。"` → 輸出 `Session: <uuid> (loaded)`；模型回覆 `沒有`。**session 可建/載，但歷史未注入模型**（與 PARITY-claude-code.md §9 一致）。
- `ommd --continue` → stderr：`error: unexpected argument '--continue' found`，exit code 2（旗標不存在）。
- `ommd --resume` → stderr：`error: unexpected argument '--resume' found`，exit code 2（旗標不存在）。
- 實測後已刪除測試 session 資料（如有）；測試 UUID 為本次一次性 `b82d3fe1-994c-433f-b86a-5ccf5a83a413`，不含敏感內容。

補充脈絡（不改寫來源語意）：
- 來源未說明 `-c` 的「最近」定義範圍（當前目錄限定？跨目錄？）；本 REQ 採「當前工作目錄限定」，見 FR-010-10。
- 來源未說明歷史注入上限與截斷策略；本 REQ 自行定義（FR-010-08／FR-010-09），並列為開放問題與 PM 確認。
- 來源未說明 `--resume` 無參數時的選擇器形式；本 REQ 採互動選單（FR-010-11），非互動模式的行為一併規定。

## 恢復後的畫面實測（CC 2.1.356、ommd v0.10.0-rc.5，2026-12-23，SA-335）
**方法：** 隔離 HOME、斷網、假金鑰、本機 stub、120 欄 pty。先以 `-p` 建立含成功、失敗工具呼叫的會話，再以互動模式恢復；長會話、控制字元、無錯誤標記與中斷的案例由該逐字稿改寫。「經典」指 `"tui": "default"`，「全螢幕」指 CC 本次的預設畫面。ommd 沒有全螢幕畫面，對照經典。

| 項目 | CC 結果 |
|---|---|
| `--resume <id>`、`--continue`、`--fork-session`、`/resume <id>` | 都重播，內容相同 |
| 內容 | 標頭之後依序顯示使用者訊息、助手文字（套用 Markdown）、工具呼叫與結果；格式與進行中相同，但沒有 `✻ … for 2s` 耗時列 |
| 範圍（經典） | 最後 200 則訊息：600 輪純文字顯示後 100 輪；300 輪含一次工具呼叫（每輪 4 則）顯示後 50 輪。沒有省略提示 |
| 範圍（全螢幕） | 全部，可捲到第一則 |
| 工具結果（經典） | Bash 顯示前 3 行與 `… +9 lines (ctrl+o to expand)`；連續的 Read 合併為 `Read 2 files · 1 failed` |
| 工具錯誤 | `⎿  Error: Exit code 3` 加錯誤內容；合併列顯示 `N failed` |
| 逐字稿沒有錯誤標記 | 不顯示為錯誤，也不顯示 `failed` |
| 有工具呼叫、沒有結果 | 顯示 `Interrupted`；不重新執行 |
| 壓縮過的會話（經典） | 從壓縮點開始：先顯示 `Conversation compacted` 與逐字稿路徑，再顯示壓縮時保留的訊息與之後的對話 |
| 壓縮過的會話（全螢幕） | 壓縮前後都顯示 |
| 會話中 `/resume` | 清除目前畫面的對話，改為重播選取的會話 |
| `--fork-session` | 重播原會話；新訊息只寫入新會話檔 |
| `-p --resume` | stdout 只有這次的回覆 |
| 重播期間 | 沒有模型請求，沒有執行工具，`PreToolUse`、`PostToolUse`、`UserPromptSubmit` hook 都沒有觸發；`SessionStart` 照常觸發 |
| 控制字元 | OSC（標題、剪貼簿）、清除畫面、BEL、BS、CR、C1 都不生效，ESC 被移除；訊息文字與成功結果中的顏色碼保留，錯誤結果的不保留 |

**ommd 現況：** `--resume`、`--continue`、`--fork-session`、`/resume` 都只印 `Session: <id> (loaded)`，歷史有送給模型，畫面沒有重播。

# 使用者故事
作為一個開發者，我想要能夠輕鬆繼續我在不同終端視圖或不同時間的 Claude Code 對話，這樣我就不必重複提供上下文或重新開始。此外，我想要能夠在背景中啟動會話來處理長時間運行的任務，同時繼續使用我的終端進行其他工作。這將提高我的工作效率和工作流程的連續性。

# 功能需求 (FR)
FR-010-01: 系統必須接受 `-c` 或 `--continue` 選項來繼續當前目錄中最最近的對話
FR-010-02: 系統必須接受 `-r` 或 `--resume [value]` 選項來透過 session ID 或名稱恢復對話，或從列表中選擇
FR-010-03: 系統必須接受 `--bg` 或 `--background` 選項來在背景中啟動會話並立即返回
FR-010-04: 當使用 `--bg` 與 `--resume <session-id>` 組合時，系統必須在相同 ID 下繼續該會話的背景運行，或啟動副本並說明此情況
FR-010-05: 系統必須提供方式來查看所有背景會話的列表及其狀態
FR-010-06: 系統必須允許用戶透過 session ID 重新連接到背景會話
FR-010-07: 會話續接（`--continue`／`--resume`／`--session-id` 載入既有會話）時，系統必須將先前的對話歷史重建為模型可見的訊息序列，注入位置在 system prompt 之後、當前輸入之前；注入內容含 user／assistant／tool_use／tool_result，不得遺漏 tool_use 與其對應的 tool_result 配對。
（訂正，2026-12-23，待 PM 審核：REQ-310 FR-310-29 合入後，恢復時不再丟棄最舊的訊息，改由自動壓縮處理；合入前本條照舊。）
FR-010-08: 歷史注入必須有上限：以 token 預算計，預設不超過模型上下文窗口的 50%（或 32,000 tokens，取較小者；可經設定調整）。超過時從最早的訊息開始丟棄，並在截斷處插入明確標記（例如 `[... 省略較早的 N 則訊息（約 M tokens）...]`），讓模型知悉歷史不完整。
FR-010-09: 截斷以「訊息組」為最小單位：tool_use 與其 tool_result 不得分割；system prompt 不參與截斷；當前輸入不參與截斷。截斷後的第一則保留訊息不得是孤立的 tool_result。
FR-010-10: `--continue` 語意：以當前工作目錄（cwd）為搜尋範圍，選擇**最後活動時間**最新的 session 予以續接；無任何可續接 session 時：非互動模式輸出錯誤至 stderr（如 `no recent session to continue`）且 exit code 為 1；互動模式顯示同義訊息並進入新會話（不得靜默建立空白續接）。
FR-010-11: `--resume` 無參數語意：互動模式顯示可選擇的 session 清單（依最近活動排序；每行含 session ID 前綴＋建立時間＋首則使用者訊息摘要），使用者選擇後載入；非互動模式（`--print`）無參數執行時輸出錯誤（如 `--resume requires a session id in non-interactive mode`）至 stderr 並 exit code 2。
FR-010-12: `--resume <id>` 語意：id 存在 → 載入該 session 並續接（含歷史注入，見 FR-010-07）；id 不存在 → stderr 輸出 `session not found: <id>` 並 exit code 1，不建立新 session；id 格式非法（非 UUID）→ 驗證錯誤、exit code 2。
FR-010-13: `--resume <name>`（名稱續接）：若支援會話名稱（見 REQ-056），以名稱精確比對；唯一命中則載入，零命中同 FR-010-12 的 not-found 行為，多重命分則列出候選並要求改用 ID（不猜測）。名稱支援為選用；未實作時 `--resume <非UUID>` 一律回報格式錯誤。
FR-010-14: 本 REQ 的歷史注入規格同時適用於 `--session-id <既有 id>` 的載入路徑（SA-042 不負責注入規格，見「邊界」節）。

## 恢復後重播歷史（SA-335）
- **FR-010-15（觸發與位置）**：互動模式以 `--resume`、`--continue`、`--session-id <既有 id>`、`--fork-session` 或 `/resume` 載入會話後，在接受輸入前，把先前的對話印在對話區。位置在歡迎標頭與 `Session: … (loaded)` 之後、底部固定區（REQ-207）上方。沒有訊息的會話不印任何內容。
- **FR-010-16（格式）**：與進行中的畫面共用同一套輸出函式，依時間序顯示使用者訊息、助手文字、工具標頭與結果摘要，格式依 REQ-200、REQ-207。不顯示進度列、耗時摘要、權限詢問、`Session` 以外的系統訊息與內部注入的內容（例：system prompt、thinking、逐字稿中的 `injected` 紀錄）。
- **FR-010-17（範圍）**：
  - 只重播最後 200 筆訊息紀錄（使用者、助手、工具結果各算一筆），對齊 CC 經典畫面；不另印省略提示。
  - 開頭若是工具結果，而對應的工具呼叫已在範圍外，略過該結果（ommd 自訂）。
  - 逐字稿有壓縮點時，從最後一個壓縮點開始，先印一行說明先前的對話已壓縮，並附逐字稿路徑。ommd 逐字稿目前沒有壓縮紀錄（讀碼），本項在有紀錄後才適用。
  - 重播範圍與送給模型的歷史（FR-010-08）各自計算，互不影響。
- **FR-010-18（工具錯誤）**：紀錄有錯誤標記（FR-172-23）時，依 REQ-200 的錯誤樣式顯示。沒有標記時以一般結果顯示，不得從內容、結束碼或文字猜測。工具呼叫沒有結果時顯示 `Interrupted`。
- **FR-010-19（沒有副作用）**：重播只讀取逐字稿，不送模型請求、不執行工具、不觸發工具與使用者訊息的 hook、不連網，也不改寫逐字稿。`SessionStart` 依既有規則觸發。
- **FR-010-20（控制字元）**：重播的所有文字，包括使用者訊息、助手文字、工具名稱、參數與結果，輸出前都要經過終端安全處理。換行與 Tab 以外的 C0、DEL、C1 與雙向控制字元不得原樣輸出，與工具結果現用的處理相同。逐字稿中的顏色碼也不保留（ommd 自訂，CC 保留）；ommd 自己加的顏色不受影響。
- **FR-010-21（`/resume` 切換）**：選定會話後，清除畫面上目前會話的對話，再重播選定的會話。取消選擇或載入失敗時，畫面與會話都不變。
- **FR-010-22（不重播的情況）**：`-p`、所有 `--output-format`、stdin 或 stdout 不是終端時不重播，輸出與現行相同。
- **FR-010-23（損壞的紀錄）**：逐字稿中無法解析的行略過，其餘照常重播，不得中止啟動。

# 歷史注入（方式＋上限＋截斷）
- **方式**：續接時，從 session store 讀取該 session 的完整事件序列，重建為模型訊息陣列，與 system prompt、當前使用者輸入組合後送往推理後端。不得僅保存 metadata（如此前實測只有 `created/loaded` 而無內容）。
- **位置**：system prompt 之後、當前使用者輸入之前；中間不得插入其他指令區塊。
- **上限**：預設 min( context_window × 50%, 32,000 ) tokens；可透過設定鍵覆寫（鍵名待定，見開放問題）；`0` 表示不限（風險自負）。
- **截斷策略**：自最早訊息起整組（message group）丟棄，直到低於預算；保留段首插入截斷標記；tool_use/tool_result 配對整組保留或整組丟棄；system prompt 與當前輸入不截斷。
- **可觀測性**：注入的訊息則數、注入的 token 估算、是否發生截斷，應可透過除錯輸出（如 `OMMD_DEBUG` 或 `--verbose`）查得。

# --continue
- 範圍：僅當前 cwd（與 CC「當前目錄中最最近的對話」一致）。
- 選擇規則：`last_activity_at` 最大者；同時間取建立較新者。
- 無候選：非互動 → stderr `no recent session to continue`，exit 1；互動 → 提示後開新會話。
- 與 `--session-id` 同時給定：`--session-id` 優先（明確 ID 勝過隱含選擇），並於 stderr 提示 `--session-id overrides --continue`。

# --resume
- 無參數＋互動：選單（最近活動排序；ID 前 8 碼＋時間＋首句摘要；支援前後翻頁或輸入過濾字串——過濾為選用，見開放問題）。
- 無參數＋非互動：錯誤＋exit 2（FR-010-11）。
- `<id>`：存在 → 載入；不存在 → `session not found: <id>`＋exit 1；格式非法 → exit 2。
- `<name>`：見 FR-010-13（依賴 REQ-056；選用）。
- 載入成功後行為同 `--session-id` 載入路徑（含歷史注入）。

# 邊界（與 SA-042／SA-010-REQ-056）
- **SA-042（`--session-id`，已 Done）**：僅負責旗標本身——接受 UUID、查找 session、`created`/`loaded` 狀態、格式驗證。**不含**歷史注入規格；其驗收不驗證模型可見性。本 REQ 的 FR-010-07/14 是 SA-042「載入」語義的上位規定：SA-042 的 AC 通過但模型看不到歷史時，仍屬本 REQ 未滿足。
- **REQ-056（FR-056-03）**：顯示名稱須出現在 `/resume` 選擇器中——`/resume` 選擇器屬本 REQ（FR-010-11）；REQ-056 的該條 AC 須待本 REQ 實作後一併驗收。
- **REQ-012（non-interactive）**：本 REQ 的非互動行為以 `--print` 路徑為準；與 REQ-012 的 `--output-format` 組合時，session 資訊欄位格式由 REQ-012 規定。
- **FR-010 不含**：背景執行（`--bg`）、`attach`、多設備雲端同步；這些維持原 FR-010-03～06 的狀態，另行驗收。

# 非功能需求
NFR-010-01: 會話恢復功能的啟用不應該顯著增加啟動時間（歷史注入在 50ms 內完成或非同步預取）
NFR-010-02: 系統應該提供清晰的文檔說明會話 ID 的格式和如何獲取它們
NFR-010-03: 背景會話應該適當管理資源使用，以避免無限制的資源消耗
NFR-010-04: 會話恢復應該保持對話的完整性，包括所有之前的工具使用和狀態
NFR-010-05: 歷史注入不得洩漏其他 session 的內容；session store 讀取須要以當前 session ID 為限。
NFR-010-06: 截斷標記必須明確可辨識，不得偽裝成使用者或助手訊息。

# 驗收條件（可測試）
AC-010-01: `ommd --continue` 於有歷史 session 的目錄（上次活動於 T）執行 → 續接該 session（`--print "剛才我們在討論什麼？"` 的回答須反映先前內容）；`--print` 路徑與互動路徑皆須通過。
AC-010-02: `ommd --resume <valid-id> --print "..."` → 輸出含載入該 session 的證據（如 `Session: <id> (loaded)`）且回答反映歷史；`ommd --resume <unknown-uuid>` → stderr `session not found: <id>`、exit 1；`ommd --resume not-a-uuid` → 格式錯誤、exit 2。
AC-010-03: 先以 `--session-id <uuid> --print "記住代號是 X-123"` 建立，再以 `--session-id <uuid> --print "代號是什麼？"` 詢問 → 回答 `X-123`（驗證歷史注入，兩輪皆 `--print`）。
AC-010-04: 歷史超過注入上限時，截斷標記出現在注入內容中，且最近 N 則訊息完整保留（以可觀察的除錯輸出或行為驗證，如詢問最早與最新事實，最新可答、最早回答「不知道/已省略」）。
AC-010-05: 無任何 session 的目錄執行 `ommd --continue --print "hi"` → stderr `no recent session to continue`、exit 1；差異 cwd 間不互相續接。
AC-010-06: `ommd --resume`（無參數）非互動 → stderr 提示需提供 ID、exit 2；互動模式 → 出現清單且可選取（以 pty 測試）。
AC-010-09: 注入位置驗證：以除錯輸出或 hook 擷取實際送出的訊息陣列，確認 system prompt 之後、當前輸入之前為歷史訊息，且無插入其他區塊。
AC-010-10: （背景會話）`ommd --bg` 在背景啟動會話並打印 session ID；`ommd --bg --resume <session-id>` 在相同 ID 續接或說明副本行為（沿用 FR-010-03/04，維持原範圍）。
AC-010-11: 互動路徑：`--resume` 選單顯示 ID 前綴＋時間＋摘要，選取後進入該會話；`/resume` 選擇器與 REQ-056 顯示名稱一致（FR-056-03 聯動驗收）。
AC-010-12: 截斷以訊息組為單位：構造含 tool_use/tool_result 的歷史使預算不足，驗證 tool_result 不與 tool_use 分離（無孤立 token_result）。

**SA-335：** 以隔離 HOME、假金鑰、本機 stub 與 pty 執行。會話 S 有三輪：Bash 印 12 行、Bash 失敗（紀錄有錯誤標記）、純文字。
- AC-010-13（FR-010-15、16）：分別以 `--resume S`、`--continue`、`--session-id S`、`--resume S --fork-session` 啟動 → 輸入前畫面依序有三輪的使用者訊息、助手文字與工具標頭；12 行的結果顯示前 3 行與 `… +9 lines`。除耗時列外，與同一段對話進行中的畫面逐列相同。底部固定區仍在最下方，可正常輸入。
- AC-010-14（FR-010-17）：600 輪純文字的會話 → 畫面與捲動區有第 501～600 輪，沒有第 500 輪。300 輪各含一次工具呼叫（每輪 4 筆）→ 有第 251～300 輪，沒有第 250 輪。
- AC-010-15（FR-010-17）：會話最後 200 筆的第一筆是工具結果 → 該結果不顯示，其餘正常。含壓縮點的會話 → 壓縮點之前的文字不出現，說明只有一行。逐字稿沒有壓縮點時，本案例後半記為不適用並寫明理由。
- AC-010-16（FR-010-18）：S 的失敗結果以錯誤樣式顯示。移除同一筆的錯誤標記後再恢復 → 以一般樣式顯示。移除工具結果 → 顯示 `Interrupted`。
- AC-010-17（FR-010-19）：恢復後不輸入，等 5 秒 → stub 收到 0 個請求；S 的工具會寫入的標記檔沒有出現；`PreToolUse`、`PostToolUse`、`UserPromptSubmit` hook 沒有執行；逐字稿逐位元組相同。
- AC-010-18（FR-010-20）：使用者訊息、助手文字、Bash 參數、工具結果各含 `ESC]0;X BEL`、`ESC]52;c;UFdO BEL`、`ESC[2J`、`ESC[31m`、CR、BS、U+009B → pty 原始輸出中沒有來自紀錄的這些序列；標題與剪貼簿未變；前後文字仍看得到。
- AC-010-19（FR-010-21）：在會話 A 對話一輪後 `/resume` 選 S → 可見畫面沒有 A 的對話，有 S 的三輪；再送一則訊息，請求含 S 的歷史，訊息寫入 S 的逐字稿。選單取消 → A 的畫面不變，下一則訊息寫入 A。
- AC-010-20（FR-010-22）：`-p "x" --resume S` 的 text、json、stream-json 輸出都不含 S 的舊文字。stdout 接到管線時也沒有重播內容。
- AC-010-21（FR-010-23）：逐字稿中間插入一行 `{bad` → 其他訊息照常顯示，可繼續對話。

# 相依
- 會話管理系統（session store、ID 產生與查找；SA-042／REQ-042-session-id.md）
- 對話存儲系統（持久化對話歷史）
- 背景處理系統（FR-010-03～06）
- 終端介面系統（AC-010-06/11 互動選單）
- REQ-012-non-interactive.md（`--print` 路徑語意）
- REQ-200、REQ-207（工具呼叫格式、底部固定區）；REQ-172 FR-172-23（錯誤標記隨紀錄保存，SA-335 的前置）
- REQ-056-session-name.md（FR-056-03 /resume 顯示名稱）
- PARITY-claude-code.md §9（現況：--session-id 可建/載、歷史不注入、--continue/--resume 不存在）

# 建議里程碑
M1 - 會話管理核心；本 REDO 涉及模型上下文組裝，建議於 session store 穩定後優先於背景會話（M2）。

SA-335（FR-010-15～23、AC-010-13～21）：開放線 v0.11.0，可延後；前置 SA-172（錯誤標記）。

# 開放問題
- 「最近」是否以 cwd 為限，或提供 `--continue --all` 跨目錄？（CC 行為限當前目錄；ommd 是否一致待 PM 確認）
- 歷史注入 token 預算的預設值（50% × context window vs 固定 32k）與設定鍵名稱。
- 截斷策略是否需要保留「首則使用者訊息」（任務原始意圖）作為釘選項？
- `--resume <name>` 名稱比對是否啟用（依賴 REQ-056 落地）；多重命中時的 UX。
- 選擇器是否支援搜尋過濾字串（`--resume <terms>`）？
- 會話資料保留期限與清理機制（沿用原問題）。
- 背景會話的資源限制（沿用原問題）。
- 多實例/多設備間的會話共享（沿用原問題）。
- 會話應儲存何處（本地檔案 vs 雲端；沿用原問題）。

---
2026-12-07 SA-010 Redo（PM 裁決，見 handoff/PARITY-pm-followup.md）

2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-335-D-179-spec-sa.md 第 2 項）新增恢復後重播歷史的 CC 2.1.356 實測、FR-010-15～23、AC-010-13～21。
