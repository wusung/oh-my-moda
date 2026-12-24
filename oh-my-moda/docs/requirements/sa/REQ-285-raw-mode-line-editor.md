# REQ-285：互動輸入 raw-mode line editor（取代 D-018 cooked mode）

**狀態：** 已採用（PM 2026-12-20，51d2b8046；backlog SA-303，P1）。2026-12-23 增列 FR-285-01 的例外（PM 核准）

## 功能描述
互動模式的輸入層改為 raw mode 逐鍵讀取，由 ommd 自行回顯與編輯，取代 D-018 的 cooked mode 紀律（終端全程 ICANON＋ECHO，由核心 line discipline 回顯與處理 backspace）。cooked mode 下程式在 Enter 前收不到任何按鍵，Tab、↑↓、Esc 都無法處理，擋住 SA-135（REQ-126 參數 Tab 補全）、SA-143（type-to-filter）與 SA-304（REQ-286 互動選單）。

**範圍只到輸入層**：逐鍵讀取、回顯、backspace／UTF-8 編輯、type-ahead、bracketed paste、Ctrl-C／Ctrl-D、結束與 panic 時還原終端。選單、補全 UI、歷史、游標移動快捷鍵不在本 REQ。技術做法（自寫或採用 crate、termios 細節）由 Lead 裁決。

## 現況（ommd）
- `crates/oh-my-moda-cli/src/line_input.rs:26`：`read_raw_line()` 以 `read_until(b'\n')` 整行讀取（D-020 另處理無效 UTF-8）。
- `crates/oh-my-moda-cli/src/render.rs:7-15`：行為合約規定 stdin ICANON／ECHO 全程開啟（D-018），預先輸入由核心回顯、應用不重印（FR-154-04/05）。
- `crates/oh-my-moda-cli/tests/d018_input_echo.rs`：4 個 PTY 測試（逐鍵回顯、backspace、預先輸入不重複回顯、結束後 ECHO 還原），其中 backspace 測試斷言輸出含核心回顯的 `\x08`，綁定 cooked mode 實作。

## Claude Code 行為（來源）
https://code.claude.com/docs/en/interactive-mode（2026-12-20 擷取）：
- `Ctrl+C`：「Interrupts a running operation. If nothing is running, the first press clears the prompt input and a second press exits Claude Code.」
- `Ctrl+D`：「The first press shows a confirmation hint and a second press within 800ms exits. When the prompt has text, `Ctrl+D` deletes the character after the cursor instead.」
- 輸入框逐鍵即時顯示、可在送出前編輯；貼上以 bracketed paste 界定（REQ-201）。
- 模型回應期間可先輸入，訊息排入佇列，回合結束後送出（queue messages）。

## 使用者故事
作為互動模式使用者，我希望打字即時看到、能用 backspace 正確刪除中文等多位元組字元、模型輸出時先打的字不會亂掉，並且 ommd 不論正常結束或當掉都把終端還原，這樣後續的 Tab 補全與選單才有基礎。

## 功能需求 (FR)
- FR-285-01（raw mode 範圍）：stdin 為 TTY 的互動模式，在顯示輸入提示期間把終端切為 raw（關 ICANON、ECHO；ISIG 處置由 Lead 定，但 Ctrl-C 語意須符合 FR-285-06）。非 TTY stdin（管線、`-p`）維持現行整行讀取與 D-020 行為，不進 raw mode。
  - **例外（ommd 自訂，PM 2026-12-23 核准）**：放不下固定底部區的終端維持整行輸入。
    - 只限 #598 不啟用底部區的情況：小於 20 欄或 10 列、讀不到終端大小、`TERM` 未設或為 `dumb`。不得擴大適用範圍。
    - 只免除逐鍵讀取，即 AC-285-01、02、04、06、07、09。其餘條文照常適用，包括離開時還原終端（FR-285-08）與已輸入的內容不遺失。
    - D-149 的規則照樣適用：詢問出現之前打的字不得當成答案。
    - 終端放大到放得下時，恢復底部區與逐鍵輸入。大小來回改變時，已輸入的內容不得遺失，包括還沒按 Enter 的部分。
    - 理由：這是極小終端的後備方式，不影響一般使用；另做一套沒有底部區的逐鍵輸入，成本不成比例。
- FR-285-02（逐鍵回顯）：每個可列印字元輸入後立即由 ommd 回顯在提示後方，不等 Enter；Enter 送出整行並換行。
- FR-285-03（backspace 與 UTF-8）：輸入緩衝以 Unicode 字元（grapheme 粗略即可，至少 code point）為單位；Backspace（`0x7f` 與 `0x08`）刪除游標前一個完整字元，螢幕同步抹除該字元的顯示寬度（CJK 全形寬 2）。不得留下半個多位元組序列。
  - **不合法的 UTF-8（PM 2026-12-24，D-185；取代原「raw 路徑不再整行丟棄」）：** 該行含不合法的位元組時，按 Enter 要顯示與 `line_input.rs` 相同的警告，並丟棄整行，不送出；下一行照常。閒置、工作中預先輸入與貼上都適用。
  - 不合法的位元組不得影響後面的合法字元，合法字元照常顯示。
  - 分次到達的合法字元要等待後續位元組，不算不合法。按 Enter 時仍不完整，或後面接了不能組成同一字元的位元組，才算不合法。
  - 不完整序列之後按 Backspace，只丟棄該序列，不算不合法。輸入列被整個清空（Ctrl+C、Ctrl+U）後，先前的不合法紀錄一併清除。
- FR-285-04（type-ahead）：模型輸出或工具執行期間使用者輸入的按鍵不得遺失、不得在輸出中重複回顯、不得與模型輸出交錯破壞畫面；下一個提示出現時，已輸入內容原樣出現在輸入緩衝（含尚未按 Enter 的部分）。已按 Enter 的內容依 REQ-308 排隊與送出（2026-12-23，D-198；取代「各自成為後續輸入」）；放不下底部區時仍依序成為後續輸入。預先輸入上限沿用 `PRETYPE_BUFFER_MAX`（NFR-154-04）。
- FR-285-05（bracketed paste）：進入 raw 時啟用 DECSET 2004，離開時關閉；`ESC[200~ … ESC[201~` 之間的內容視為一次貼上，交給 REQ-201 處理（折疊、不拆成多次提交）；貼上內容中的換行不觸發送出。
- FR-285-06（Ctrl-C）：模型執行中 → 中斷當前操作（現行中斷語意不變）；閒置且輸入有內容 → 清空輸入；閒置且輸入為空 → 第一次顯示提示，再按一次結束 session（對標 CC）。
- FR-285-07（Ctrl-D）：輸入有內容時的「刪除游標後一個字元」依賴游標移動，延到日後游標 REQ（PM 2026-12-20，OQ-3）；本 REQ 只規定輸入為空 → 第一次顯示確認提示，800 ms 內再按一次結束 session（對標 CC）。
- FR-285-08（終端還原）：以下任一情況都必須還原進入前的 termios 與關閉 bracketed paste（`ESC[?2004l`）：正常結束、Ctrl-C／Ctrl-D 結束、`/exit`、stdin EOF、SIGTERM／SIGHUP、Rust panic（panic hook）。執行外部互動程式（如 `!` shell、`$EDITOR`）前切回 cooked，返回後再進 raw。
- FR-285-09（未支援的控制鍵）：方向鍵、Tab、Esc 等本 REQ 未定義的按鍵與 escape sequence 必須被完整解析並丟棄（或交給上層註冊的處理器），不得把殘餘位元組當成文字插入（例：`[A`）。上層（REQ-286 選單、REQ-126 補全）透過按鍵事件介面接手。
- FR-285-10（render 合約更新）：`render.rs` 開頭的 D-018 行為合約改寫為 raw-mode 合約；FR-154-04/05 的「不重複回顯」目標維持。

## 非功能需求 (NFR)
- NFR-285-01：按鍵到回顯延遲在一般終端 < 50 ms（PTY 測試以讀到回顯為準）。
- NFR-285-02：模組化：輸入層獨立模組（如 `cli/src/line_editor/`），按鍵解析、緩衝編輯、終端模式切換分檔；單元測試放子模組 `tests.rs`；PTY 測試放 `tests/`。
- NFR-285-03：Linux 與 macOS 皆可用；Windows 由 Lead 裁決（至少不得破壞 Windows 建置，見 D-040 `cfg(unix)` 先例）。
- NFR-285-04：`cargo test --workspace` 全綠；`sa154_interactive_rendering` 既有測試語意不變（必要時隨合約更新斷言，PR 說明逐條列出）。

## 非目標
- 選單元件與 `/effort` 等選單命令（REQ-286）、Tab 補全（REQ-126）、type-to-filter（SA-143）。
- 輸入歷史 ↑↓、游標左右移動、`Ctrl+A/E/K/U/W/Y`、多行輸入（`Shift+Enter`、`\`＋Enter）、vim 模式（REQ-077）、外部編輯器（`Ctrl+G`）。以上之後各自 REQ；本 REQ 的按鍵事件介面須能容納它們。

## 驗收條件（可測試；PTY 黑箱＋本機假 moda 端點）
- AC-285-01（逐鍵回顯，重定 `d018_per_key_echo_visible_before_enter`）：PTY 中逐字輸入 `2+3=?`，**未按 Enter 前**輸出已含 `2+3=?`；按 Enter 後假端點收到含 `2+3=?` 的請求。
- AC-285-02（backspace，重定 `d018_backspace_edits_line`）：輸入 `2+3=?`、Backspace、`!`、Enter → 假端點收到 `2+3=!`。**不再斷言輸出含核心回顯的 `\x08`**；改斷言螢幕（以 vt100 解析器重建最終畫面）上提示行顯示 `2+3=!`。
- AC-285-03（UTF-8）：輸入 `你好a`、Backspace×2、`嗎`、Enter → 假端點收到 `你嗎`；過程無 `not valid UTF-8` 警告；最終畫面提示行顯示 `你嗎`，無殘留半形空白錯位。
- AC-285-04（type-ahead，重定 `d018_pretyped_input_not_double_echoed`）：假端點延遲 2 秒回應期間輸入 `2+3=?`（不按 Enter）；下一提示出現後按 Enter → 假端點第二次請求含 `2+3=?`；整段輸出中 `2+3=?` 字串在回應期間與提示後合計只顯示一次（vt100 最終畫面亦只一次）。另輸入兩行（各自 Enter）→ 依 REQ-308 AC-308-02 合成第 2 次請求；`ac154_multi_line_pretype_in_order` 隨 D-198 改寫，放不下底部區時仍為第 2、3 次請求。
- AC-285-05（bracketed paste）：送 `ESC[200~a\nb\nc\nd\nESC[201~` 再 Enter → 假端點只收到 **1** 次請求，內容含 `a\nb\nc\nd`；進入提示時輸出含 `ESC[?2004h`。
- AC-285-06（Ctrl-C）：閒置輸入 `abc` 後 Ctrl-C → 輸入被清空（再按 Enter 不送出任何請求）；空輸入連按兩次 Ctrl-C → session 結束、exit 0。模型回應中 Ctrl-C → 該回合中斷、回到提示。
- AC-285-07（Ctrl-D）：空輸入按一次 Ctrl-D 顯示確認提示且不結束；800 ms 內再按一次 → session 結束、exit 0；超過 800 ms 再按只再次顯示提示。（有內容時 Ctrl-D 不在本 AC 驗收範圍，PM 2026-12-20 OQ-3。）
- AC-285-08（終端還原，重定 `d018_echo_restored_after_session_exit`）：以下每種結束方式後，對 PTY slave 執行 `tcgetattr` 驗證 ICANON 與 ECHO 均恢復開啟，且輸出最後含 `ESC[?2004l`：(a) `/exit`；(b) 兩次 Ctrl-C；(c) 兩次 Ctrl-D；(d) stdin EOF；(e) SIGTERM；(f) 以測試用環境變數觸發 panic（由 Lead 定名稱）。
- AC-285-09（未支援按鍵不污染）：輸入 `ab`、↑、Tab、Esc、`c`、Enter → 假端點收到 `abc`（不得含 `[A`、`\t`、`\x1b`）。
- AC-285-10（非 TTY 不變）：`printf '2+3=?\n' | ommd` 與 `ommd -p '2+3=?'` 行為與現行相同（不輸出 `ESC[?2004h`、不改 termios）；D-020 非 TTY 無效 UTF-8 仍為明確錯誤 exit 1。
- AC-285-11：`d018_input_echo.rs` 的 4 個測試依 AC-285-01／02／04／08 改寫（測試檔可更名為 `req285_*`，PR 說明列出對應），`cargo test --workspace` 全綠。
- AC-285-12（例外的範圍）：PTY 分別設為 19 欄×24 列、80 欄×9 列、0×0（讀不到大小），以及 80×24 但 `TERM` 未設、`TERM=dumb` → 不顯示底部區；輸入 `2+3=?` 後按 Enter，假端點收到一次含 `2+3=?` 的請求。對照：20 欄×10 列且 `TERM=xterm-256color` → 有底部區，AC-285-01 通過。
- AC-285-13（大小來回改變）：每次以 `TIOCSWINSZ` 改變大小並送出 SIGWINCH，等畫面更新後再繼續輸入。
  - (a) 80×24 輸入 `ab`（不按 Enter）→ 改為 80×9，輸入 `cd` → 改回 80×24，輸入 `ef` 後按 Enter → 假端點只收到一次請求，內容為 `abcdef`。改回後、輸入 `ef` 之前，底部區已顯示 `abcd`。
  - (b) 從 80×9 開始輸入 `ab` → 改為 80×24，輸入 `c`、Backspace、`d` 後按 Enter → 收到 `abd`，且 `d` 在按 Enter 前已顯示。
  - (c) 80×24 輸入 `ab` → 改為 80×9，直接按 Enter → 收到 `ab`。
  - (d) 模型回應期間重做 (a) → 回合結束後的下一次請求為 `abcdef`，沒有遺失或重複。
  - (e) 以 `你好` 取代 `ab` 重做 (a) → 內容完整，沒有無效 UTF-8 警告。
- AC-285-14（例外中的終端還原）：80×9 啟動，以及 80×24 啟動後改為 80×9，各以 `/exit`、stdin EOF、SIGTERM 與測試用 panic 結束 → termios 與啟動前相同，輸出最後含 `ESC[?2004l`。
- AC-285-15（例外中的核准詢問，D-149）：80×9，回合進行中先輸入 `y` 並按 Enter，之後才出現核准詢問 → 命令不執行，詢問仍在等待；詢問出現後輸入 `y` 並按 Enter → 執行。先輸入的 `y` 依 D-149 保留為下一則訊息的輸入。
- AC-285-16（不合法的 UTF-8，D-185）：IUTF8 開與關各執行一次。
  - (a) 分別送出 `e4 b8`＋「中文測試」、`ff`＋「中文測試」、Big5 編碼的「刪除測試 ok」，各按 Enter → 每次都顯示警告，假端點收到 0 次請求；接著輸入 `ok` 並按 Enter → 只收到一次請求，內容為 `ok`。前兩例按 Enter 前，輸入列完整顯示「中文測試」。
  - (b) 以貼上送出 `ff`＋「中文測試」後按 Enter → 結果同 (a)。
  - (c) 「中」的 3 個位元組分 3 次送出，每次間隔 200 毫秒，再按 Enter → 收到「中」，沒有警告。
  - (d) 送出 `ff`＋`ab`，按 Ctrl+C 清空，再輸入 `ok` 並按 Enter → 收到 `ok`，沒有警告。

## 相依
- D-149（核准詢問只採用詢問出現後的輸入）、D-150（PTY 測試輔助）：須先合入 main。
- D-018（被取代的 cooked mode 合約）、D-020（無效 UTF-8 處理）、REQ-154（互動渲染 FR-154-04/05）。
- REQ-201（bracketed paste 折疊；本 REQ 提供貼上界定，折疊顯示屬 REQ-201）。
- 被本 REQ 擋住：REQ-286（SA-304）、REQ-126（SA-135）、SA-143。

## 建議里程碑
M1：P1，SA-135／SA-143／SA-304 的前置。

## 優先序與規模
P1／L（終端模式、按鍵解析、type-ahead 與還原路徑，PTY 測試量大）。

## 依賴關係圖（Mermaid）
```mermaid
graph LR
  D-018[D-018 cooked mode 合約] -. 取代 .-> REQ-285[REQ-285 raw-mode line editor SA-303]
  REQ-154[REQ-154 互動渲染] --> REQ-285
  REQ-285 --> REQ-201[REQ-201 貼上折疊]
  REQ-285 --> REQ-286[REQ-286 互動選單 SA-304]
  REQ-285 --> REQ-126[REQ-126 Tab 補全 SA-135]
  REQ-285 --> SA-143[SA-143 type-to-filter]
```

## 開放問題（待裁決）
- OQ-1（Lead）：自寫或採用 crate（crossterm／rustyline／reedline 等）；採用 crate 須能嵌入現有渲染、不接管整個畫面。
- OQ-2（Lead）：type-ahead 期間（模型輸出中）是否保持 raw 並由 ommd 緩衝，或輸出期間暫回 cooked＋關 ECHO；只要 AC-285-04 成立即可。
- OQ-3（已裁決，PM 2026-12-20）：AC-285-07 只驗空輸入連按兩次 Ctrl-D；有內容時刪字待日後游標 REQ。已反映於 FR-285-07、AC-285-07。

### Lead 裁決（2026-12-20）
- **OQ-1：用 crossterm（cli 已依賴 `crossterm = "0.29.0"`）做 raw mode 與按鍵事件；行編輯緩衝與重繪自寫**，放新模組（例：`cli/src/line_editor/`，一個功能一個檔）。不採 rustyline／reedline：兩者接管整行渲染與歷史，與 REQ-201 貼上折疊、REQ-286 選單、REQ-126 補全的自訂顯示衝突，也難保 Windows（D-040）以外的行為一致。不新增相依。
- **OQ-2：整個互動 session 保持 raw，由 ommd 讀鍵執行緒緩衝 type-ahead**；模型輸出期間收到的按鍵只入緩衝、不回顯，下一個提示出現時把緩衝內容一次畫進輸入列（滿足 AC-285-04「只顯示一次」）；緩衝中已按 Enter 的行依序成為後續請求。不採「輸出期間暫回 cooked＋關 ECHO」：模式切換的時間窗會掉字或重複回顯（即 D-018 的成因）。
- 連帶要求：raw 下 ISIG 關閉，Ctrl-C 由按鍵事件對應到既有的中斷處理（行為與現行 SIGINT 相同）；以 RAII guard＋panic hook 在正常結束、錯誤結束與 panic 時還原終端；非 TTY stdin 維持現行整行讀取，不進 raw。

## 變更紀錄
- 2026-12-24：FR-285-03 依 D-185 改為不合法的 UTF-8 警告並丟棄整行，新增 AC-285-16（PM，lead 提出；/home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-swe-20262391.md）。
- 2026-12-23：FR-285-04、AC-285-04 的已送出內容改依 REQ-308（D-198，PM）。
- 2026-12-20：初版（依 PM backlog 1bed54ae0、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-135-prereq-pm.md）。
- 2026-12-20：PM 採用（backlog 51d2b8046，SA-303）；OQ-3 已裁決，FR-285-07／AC-285-07 移除有內容時的 Ctrl-D 行為。
- 2026-12-23：FR-285-01 增列例外：放不下固定底部區的終端維持整行輸入（PM 核准，/home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-gap-after-598-pm.md Reply 第 1 點）。新增 AC-285-12～15；Lead 裁決 OQ-2 的「整個 session 保持 raw」不適用於此例外。狀態改為已採用。
