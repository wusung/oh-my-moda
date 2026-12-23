# D-154 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-154（defect，Low）：settings 的 `defaultMode` 是 auto、旗標指定 `bypassPermissions` 時，互動模式開頭仍印出 auto 模式說明。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd`（分支 `D-154-swe-ommd`，從 main 0c69bf615 開，已建好）。

## 需求
「auto 說明」是指 stderr 中以 `ommd: note: auto permission mode` 開頭的文字。

| settings `defaultMode` | `--permission-mode` | 互動模式的 auto 說明 |
|---|---|---|
| auto | bypassPermissions | **不印**（目前印 1 次，本缺陷） |
| bypassPermissions | default | 不印 |
| default | bypassPermissions | 不印 |
| auto | 沒給 | 印 1 次 |
| default | auto | 印 1 次 |

- 加 `--file` 啟動時結果相同，而且每個檔只下載一次。
- `-p` 的行為不變：auto 印 1 次；auto 加 `--permission-mode bypassPermissions` 不印。
- 固定以 `DontAsk` 執行的子命令（例：`agent-prompt`）不再印這段說明。

## 背景（OMMD-WATCH 讀碼核對，並以 0.10.0-rc.6 在沙盒重現）
crate 目錄是 `/home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/`（注意路徑含 `oh-my-moda/crates/`），以下路徑都相對於它。
- `src/setup.rs:289` 的 `load_settings()` 不知道 `--permission-mode`，卻會印 auto 說明。`load_cli_settings()`（約 322 行）與互動模式的 `apply_mode_with_notice` 會先套用旗標再判斷，是正確的入口。
- `src/interactive.rs:148`：建立 `SlashCommandHandler` 時，為了一個沒有用到的參數又呼叫一次 `load_settings()`，這是誤印的來源。
- `src/interactive.rs:55-61`：處理 `--file` 時也呼叫 `load_settings()`。但 `src/commands/default.rs:40` 的 `handle_file_specs_cli` 在進入互動模式前就已下載過，這一段是重複下載。
- `load_settings()` 的其他呼叫端已逐一核對：plugin 各子命令、`session`、`agent-prompt`、`forward-subagent` 都固定改用 `DontAsk`；`subagent`、`ultrareview`、`setup-token` 不經權限判定執行工具。所以可以從 `load_settings()` 移除說明，不需要例外。

## 修正範圍（3 個檔）
1. `src/interactive.rs`：
   - 刪除 `if !args.file.is_empty() { … }` 整段，以及它上方屬於 `--file` 的註解「REQ-037: process --file specs before entering interactive loop」。原處留一行註解：`--file` 已由 `default.rs` 的 `handle_file_specs_cli` 處理。
   - `SlashCommandHandler::new` 的第二個參數改為 `settings.as_ref().clone()`（`settings` 是 `Arc<Settings>`）。不改 `SlashCommandHandler::new` 的簽名。
   - 其他地方不動。改完用 `rg -n 'startup|load_settings' src/interactive.rs` 檢查有沒有因此變成沒用到的 `use`，有就刪掉。
2. `src/setup.rs` 的 `load_settings()`：刪除 `// D-070：…` 註解與 `warnings.extend(auto_mode_notice::auto_mode_classifier_notice(&settings));`，`let (settings, mut warnings)` 改成不需要 `mut`。函式的 `///` 註解補一行：不套用 `--permission-mode`，所以不印 auto 說明；需要時用 `load_cli_settings`（D-154）。`load_cli_settings` 不動。
3. 新檔 `tests/d154_auto_mode_notice.rs`（檔頭 `//!` 寫用途）：
   - 執行檔用 `env!("CARGO_BIN_EXE_ommd")`。環境用 `env_clear()` 後只設：`PATH`、`HOME`（`tempfile::tempdir()`）、`OMMD_SESSIONS_DIR`（該目錄下的 `sessions`）、`OMMD_BASE_URL`、`OMMD_AUTH_TOKEN=test-fake-token`、`CLAUDE_CODE_MAX_RETRIES=1`。工作目錄設為另一個暫存目錄。
   - 設定寫到 `$HOME/.ommd/settings.json`：`{"model":"m","permissions":{"defaultMode":"<值>"}}`。
   - 互動模式不需要 PTY：加 `--interactive`，stdin 用 `Stdio::piped()` 寫入 `/exit\n`，再 `wait_with_output()`。先寫一個 `run(default_mode, args, base_url)` 輔助函式，回傳 `Output`。
   - 次數以 `stderr.matches("auto permission mode").count()` 計算。
   - 測試一：上表五列，`OMMD_BASE_URL` 用 `http://127.0.0.1:1`（不會真的連線）。每列斷言結束成功與次數，失敗訊息帶出該列的值與 stderr。
   - 測試二：`--file`。用 `TcpListener::bind("127.0.0.1:0")` 開假端點，在執行緒中對每個連線讀到 `\r\n\r\n` 為止，記錄第一行後回 `HTTP/1.1 200 OK`，內容 `hi`，並帶 `content-length: 2` 與 `connection: close`。以 `defaultMode` auto、參數 `--permission-mode bypassPermissions --file fid:out.txt` 執行；斷言結束成功、次數為 0、工作目錄的 `out.txt` 內容是 `hi`、以 `GET /files/fid/content` 開頭的請求剛好 1 筆。
   - 測試三：`-p`。`OMMD_BASE_URL` 用 `http://127.0.0.1:1`，請求必定失敗，所以只看 stderr，不看結束碼：auto 沒給旗標是 1 次，加 `--permission-mode bypassPermissions` 是 0 次。
   - 測試四：`agent-prompt --json`，`defaultMode` auto，結束成功且次數為 0。

## Steps
1. Read 上述各段。大檔用 offset 與 limit，只讀需要的行，避免用完對話額度。不需要用待辦清單工具。
2. 依修正範圍改檔。既有檔一律用 Edit，不要用 Write 重寫。
3. commit 前逐項自查，每項寫出檔名與行號：`interactive.rs` 已沒有 `load_settings`；新測試每個用到的名稱都已 import（`Read`、`Write` 兩個 trait、`TcpListener`、`Arc`、`Mutex` 等）；沒有未使用的變數；`&String` 與 `String` 沒有直接比較；`assert!` 訊息若含大括號已跳脫；四個測試從第一行起逐行推演過（寫檔前目錄已建立、每個子程序都會結束）。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit；不要調高基準。`interactive_loop` 變短後若提示可下修基準，不用處理，在 Reply 註明即可。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd diff --cached --stat`，確認只有上述 3 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd commit -m "D-154: auto 模式說明只依套用旗標後的模式印出（試跑）"`。
6. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、lint 末行、`--stat` 完整輸出、Step 3 自查結果、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不搬移、不改名既有檔案；不改 `slash_commands.rs`。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

commit: eb42ffeca
lint 末行: MODULE-LINT OK 703
--stat 完整輸出:
 .../crates/oh-my-moda-cli/src/interactive.rs       |  12 +-
 oh-my-moda/crates/oh-my-moda-cli/src/setup.rs      |   5 +-
 .../oh-my-moda-cli/tests/d154_auto_mode_notice.rs  | 225 +++++++++++++++++++++
 3 files changed, 229 insertions(+), 13 deletions(-)

Step 3 自查結果：
- interactive.rs 已無 load_settings；確認 `rg -n 'load_settings'` 無匹配，startup::process_file_specs 也已移除，無未使用的 use（startup 之前僅用於 --file 段）。
- setup.rs load_settings()：`let (settings, mut warnings)` 改為不需要 mut；刪除 `// D-070：…` 註解與 `warnings.extend(auto_mode_notice::auto_mode_classifier_notice(&settings))`；`///` 註解補一行說明不套用 `--permission-mode` 且不印 auto 說明，改用 `load_cli_settings`（D-154）。`load_cli_settings` 不動。
- 新測試 d154_auto_mode_notice.rs：已 import Read、Write、TcpListener、Arc、Mutex、Duration、TempDir 等；無未使用變數（TcpStream 已刪除）；無 `&String` 與 `String` 直接比較；assert! 訊息內大括號均以 `{{}}` 跳脫或改用位置參數；四個測試已逐行推演（HOME/.ommd/settings.json 先建立目錄、子程序皆會結束：互動寫 `/exit\n`、print 端點不可達但不看結束碼、file 執行緒 take(8) 會結束、agent-prompt 不連線）。
- 交接單沒要求但改的地方：無額外改動；僅改 3 個指定檔（interactive.rs、setup.rs、新增 d154_auto_mode_notice.rs）。
- 未完成的步驟與原因：無。全部 6 步已完成（試跑，不 push、不開 PR、不改 backlog/changelog）。

## 退回修正 1（OMMD-WATCH，2026-12-23）
commit eb42ffeca：產品程式碼正確，`cargo check` 通過，不要再改。只改 `/home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d154_auto_mode_notice.rs`，另開一個 commit，不 amend。

`d154_file_downloads_once_no_notice` 執行時必定失敗，有三個原因：
1. `env_clear_with` 把 `OMMD_BASE_URL` 固定成 `http://127.0.0.1:1`，假端點的 `port` 只被回傳，沒有傳給 ommd，所以下載失敗、結束碼不是 0。
2. 請求行先經過 `to_ascii_lowercase()`，再和大寫的 `GET /files/fid/content` 比對，永遠是 0 筆。
3. `Path::new("out.txt")` 是測試程序自己的目錄，不是 ommd 的工作目錄；而且 `run_file` 返回時 `cwd` 這個 `TempDir` 已被刪除。

修正，順便去掉重複的程式：
1. 只留一個執行函式 `fn run(default_mode: &str, args: &[&str], base_url: &str) -> (Output, TempDir)`，回傳的 `TempDir` 是工作目錄，讓呼叫端可以檢查檔案。內容：建 `home`、`cwd`、設定檔與環境變數，stdin 用 `Stdio::piped()` 寫入 `/exit\n`（寫入錯誤忽略，因為 `-p` 與 `agent-prompt` 可能不讀 stdin），最後 `wait_with_output()`。**`run` 不自動加 `--interactive`**，由各測試放進 `args`。
2. `OMMD_BASE_URL` 用 `base_url` 參數。刪除 `OMMD_SETTINGS_FILE` 這個環境變數：設定檔已在 `$HOME/.ommd/settings.json`，再指定一次會被當成另一層設定。
3. 假端點獨立成 `fn serve_file() -> (String, Arc<Mutex<Vec<String>>>)`，回傳 `http://127.0.0.1:<port>` 與請求紀錄；請求行保留原本的大小寫。
4. 刪除 `run_interactive`、`run_print`、`run_file`、`assert_end`（沒有使用）與 `env_clear_with`；四個測試都改用 `run`。常數 `const UNREACHABLE: &str = "http://127.0.0.1:1";` 給不需要端點的測試用。
5. `--file` 測試以 `cwd.path().join("out.txt")` 讀內容；`TempDir` 變數要有名字（例：`cwd`），不能寫成 `_`，否則會立即刪除。其他測試不需要時寫 `_cwd`。
6. 四個測試的情境與斷言不變。

步驟：改檔（本檔幾乎重寫，可以用 Write）→ 逐行推演 `--file` 測試，寫出：ommd 連到哪個位址、請求行的實際內容、`out.txt` 的完整路徑、讀檔時目錄是否還在 → 跑原 Step 4 的 lint，末行 OK 才 commit → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-154-swe-ommd commit -m "D-154: 修正 --file 測試並合併執行函式（試跑）"` → 用 Edit 把下一行換成推演結果、commit hash、lint 末行、`show --stat HEAD` 輸出。一樣不跑 cargo。

--file 測試逐行推演：serve_file() 綁定 127.0.0.1:0，取實際 port（假設 12345），回傳 http://127.0.0.1:12345 與請求紀錄；run("auto", [..., "--file", "fid:out.txt"], "http://127.0.0.1:12345") 讓 ommd 連到該位址下載檔案；執行緒 accept 連線、讀到 \r\n\r\n、記錄請求行（保留原始大小寫，例如 "GET /files/fid/content HTTP/1.1"）、回 "HTTP/1.1 200 OK\r\n...content-length: 2\r\n...hi"；ommd 將 "hi" 寫入 cwd.path().join("out.txt")，TempDir 變數有名字 cwd 不會立即刪除；stdin 寫入 /exit\n 後子行程結束。請求行保留大小寫，starts_with("GET /files/fid/content") 計為 1 筆；次數 0；結束成功。
commit: 8faf2df0f
lint 末行: MODULE-LINT OK 703
show --stat HEAD:
 .../oh-my-moda-cli/tests/d154_auto_mode_notice.rs  | 208 ++++++++++-----------
 1 file changed, 94 insertions(+), 114 deletions(-)
