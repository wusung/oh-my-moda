**Task ID:** SA-159
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，安全（URL 全部內容由攻擊者控制）。**可派**
**前置：** #1144。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-159-swe-<n>`（`<wt>`，分支 `SA-159-swe-<n>`，從 main 建）

# deep links（`ommd://open?q=&cwd=&repo=`），一期僅 Linux

## 依據

- REQ-159 依 PM 裁決的修訂（`7bc12fcc0`）已在 main，backlog 派工前置已滿足。依 REQ 檔尾各節與 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-159-pm-ruling.md`；前段的 `claude-cli://` 是 CC 引文，不實作。
- main 的 `crates/` 查無實作，無 SA-159 分支。

## 檔案與插入點（main `6b6a4d103`，開工時重核）

- 新 `cli/src/deep_link/{mod,parse,launch,prefill,seen_clones,register}.rs`；`lib.rs` 依字母序加一行。
- `args.rs`（494 行）：兩個隱藏旗標 `--handle-uri <URL>`、`--deep-link-payload <B64>`。**不可做成子命令**：`workspace_trust.rs`（約 92）對子命令不要求信任。
- `main.rs`（約 120，`input_format::check` 後）一行 `deep_link::enter(..)`：handler 模式在此結束；會話模式在此切目錄。須早於 `register_cwd`、`apply_config`、`at_startup`。`main.rs` 197／200，D-414 合入後餘 2 行。
- 預填、seen-clones 寫入：`interactive.rs` `read_stdin_units` 開頭呼叫一次（`interactive_loop` 在 baseline，不得增行）。
- 註冊觸發：`interactive/queued.rs` `submit`，僅互動 TTY。
- 警示行：`bottom_bar.rs`（640／800）加欄位；送出或清空輸入列時移除。

## 解析

- URL 上限 64 KiB；只收 `ommd://open`；同名參數重複即拒絕。
- percent 解碼只做一次；不完整 `%`、非法 UTF-8 拒絕；`+` 不轉空白。
- `q`：CRLF 轉 LF；除 `\n`、`\t` 外控制字元拒絕；`terminal_chars::is_invisible` 命中者換成可見 `<U+XXXX>` 並在警示行註明（先核對它涵蓋全部 bidi 控制字元）；超過 5,000 字元截斷並註明。
- `cwd`：絕對路徑；拒絕 `//` 開頭、`..` 段、控制與不可見字元、不存在或非目錄。`canonicalize` 後才用，顯示一律跳脫。
- `repo`：`owner/name` 各限 `[A-Za-z0-9._-]`，不得為 `.`、`..`。只當 JSON 鍵查詢，永不拼路徑、不 clone、不連網。有 `cwd` 就忽略 `repo`。

## 啟動終端

- `.desktop`：`Exec="<exe>" --handle-uri %u`、`Terminal=false`、`MimeType=x-scheme-handler/ommd;`。
- exe 路徑依 Desktop Entry 規則跳脫（引號內 `"` `` ` `` `$` `\`，外層反斜線再跳脫，`%` 寫 `%%`）。含換行、控制字元、`=` 或結尾 ` (deleted)` 不註冊。
- handler 驗完把參數編成 base64url 傳給子行程；終端 argv 不含任何攻擊者原文；子行程重新驗證。
- 一律 execvp 多參數，禁 `sh -c`；`$TERMINAL` 視為單一程式名，不切字。
- 每種模擬器各一行旗標。`xfce4-terminal`、`terminator` 用 `-x`（`-e` 會交給 shell 解析）；`x-terminal-emulator` 先解析連結目標。
- spawn 時移除 `OMMD_TRUST_WORKSPACE`，不加 `--trust-workspace`。終端常駐行程可能自帶該變數，deep link 會話須在單次信任設定後清掉（`config/src/trust.rs` 加清除函式）。

## 預填（不得自動送出）

- 位元組不得含裸 `\n`。不可直接用 `restore_input::put_back`（超過 800 字元或 3 行會折成佔位符，無法檢閱）：另寫編碼，一般字元逐字，換行與 Tab 各自成一個 `Item::Paste`。
- 輸入列上方先把完整 `q`（跳脫後）印到對話區供捲動；超過 1,000 字元加字數提示。
- 依 `strip_zero_width`＋`trim` 後內容加第二行警告：`/`、`!`、`#` 開頭、含 `@`（送出會附上檔案，例如家目錄私鑰）、`exit`／`quit`。
- 逐行模式（`put_back` 條件不成立）：不預填，只印跳脫後全文與說明。
- **必實測：** 多行預填後把終端縮到放不下底部區，`bar_input.rs`（約 112）看到貼上內容的 `\n` 會改走讀行，讀碼推測可能自動送出；須修到零請求。
- 有 `initialPrompt` 或其他待送訊息時，送完再預填。

## 註冊與 seen-clones

- `disableDeepLinkRegistration`：任一層 `"disable"` 即不註冊；managed 讀 D-414 快照；型別錯視為停用並警告；鍵加入 D-417 表。
- headless（三個變數皆空或無 `xdg-open`）：不寫檔，每行程 stderr 一次「headless 環境，deep link 未註冊」。
- 只寫 `$XDG_DATA_HOME`（非絕對路徑忽略）；整檔原子覆寫。
- seen-clones：信任判定之後才執行 git；0600、原子寫入；解析失敗保留原檔、警告、本次不寫。

## 行數與重疊

- 不得增加 baseline 項目（`interactive_loop` 197、`async_main` 444）；`interactive.rs` 700／800。
- 同檔未併入分支（squash 合併會留分支，派工前核對 PR 狀態）：SA-396（`bar_input`、`restore_input`、`bottom_bar`，建議先合）、D-425、D-350、D-414、SA-258、SA-384、SA-366、SA-050、SA-369。與 SA-163 不並行。

## 測試（`cli/tests/it/sa159_*.rs`，依字母序登記；先寫）

全部隔離 `HOME`、`XDG_DATA_HOME`、`XDG_STATE_HOME`、`XDG_CONFIG_HOME`；假 `PATH` 放假 `xdg-open` 與終端腳本（記 argv）；127.0.0.1 stub、假金鑰。每個反例配只改一項的對照。
- `cwd` 含／不含 `..`、U+202E；`repo=a/..`／`a/b`。
- `q` 5,000／5,001；`%0A`／`%1B`；`%E4`／完整 UTF-8；`ommd://bogus`／`ommd://open`。
- 預填後零模型請求／按 Enter 後一次（含多行與縮放）。
- `q` 含 `$(touch x)`、引號、`;`：標記檔不存在，終端 argv 不含原文。
- 未信任目錄出現信任框／已信任不出現；帶 `OMMD_TRUST_WORKSPACE=1` 仍出現。
- `/x`、`@f` 有警告／一般文字沒有。
- 有／無 `DISPLAY`、停用鍵；只啟動／送出一則後才註冊。
- seen-clones：GitHub／非 GitHub origin；壞檔不被覆寫。
- 既有互動 PTY 測試若繼承 `DISPLAY`、`XDG_DATA_HOME`，可能寫到沙盒外或多出 stderr 行，須確認。

## 步驟

- 兩個 PR：(1) 解析、啟動、預填、警示、seen-clones；(2) 註冊與停用鍵。註冊不得早於 handler 合入。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli -p oh-my-moda-config --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，通過才 commit（`SA-159:`）。本機不跑 `cargo test`／`cargo build`。
- commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa159_`（項數大於 0）。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`（含：不讀寫 `claude-cli://`、GitHub 須用 code block、任何 clone 可自稱某 slug 故須看標頭路徑）；`<wt>/docs/notes/swe/SA-159.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead 後停下。

## 派工前確認

- **lead（本單取括號預設）：** 逐行模式預填（不預填）；`q` 的不可見字元（顯示 `<U+XXXX>`，不拒絕）；`/`、`@` 預填（只警告；更嚴做法是 deep link 那一則關閉 `@` 展開，建議考慮）；是否另跑 `xdg-mime default`（不跑；只放檔案能否生效未實測）。
- **sa：** FR-159-13 寫警示行在輸入框「上方」，引用的 CC 原文是下方，請釐清。CC 未實測：`+`、未知／重複參數、`cwd` 不存在、超長 `q` 呈現、`/`／`!`／`@` 預填、停用鍵對已註冊 handler 與型別錯誤、部分編輯後警示行。

## Reply

### Lead（2027-01-01 09:20）

仍未派：前置 SA-396（PR #1144）OPEN；CI 全過、無衝突，在合併佇列中。

### Lead 定案（2027-01-01）

- 逐行模式：不預填，採本單預設。
- 不可見字元：顯示為 `<U+XXXX>`，不拒絕。
- `/`、`!`、`@` 開頭或含 `@`：先採「只警告」；sa 測出 CC 的做法後照 CC。CC 若沒有防護，再由 pm 決定是否對 deep link 那一則關閉 `@` 展開。
- `xdg-mime default`：先不執行，因為會改使用者的預設程式。第 2 張 PR 開工前，由 triage 在隔離的 `XDG_DATA_HOME`、`XDG_CONFIG_HOME` 確認只放檔案是否生效。
- 縮放終端後可能自動送出：列為第 1 張 PR 的必過測試，修到零請求才算完成。若一般貼上的多行內容也會這樣（與 deep link 無關），立刻回報 lead，另開缺陷。
- 派工時機：SA-396 合入後，兩者都改輸入列。

### Lead 定案補充（2027-01-01，sa 實測 `63894beef`）

- CC 對 `/`、`@` 預填都沒有防護：按 Enter 就執行斜線命令或展開檔案。本單採「預填、不自動送出、警示行寫明」：`/` 寫明會執行命令，`@` 寫明會附上哪些檔案。不關閉展開，除非 pm 另行裁決。
- `!` 開頭：不進入 Bash 模式，當一般文字送給模型（照 CC）。測試：預填 `!touch x` 後按 Enter → 檔案不存在，模型收到原文；對照：使用者自己輸入時照現行行為。
- 警示行放在輸入框**下方**（FR-159-13 已修訂）。

### PM 定案（2027-01-01，REQ-159）

超長的 `q` 改為**拒絕**（照 CC），取代本單「超過 5,000 字元截斷並註明」。測試：5,000 字元接受；5,001 字元拒絕、不開啟會話，並有訊息。警示行的做法照 Lead 定案。

### lead 稽核（2027-01-01）

未派。等 SA-396（PR #1144）合入。
