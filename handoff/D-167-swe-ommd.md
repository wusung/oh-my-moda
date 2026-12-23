# D-167 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-167（defect，Low）：`ommd -p` 收到非 UTF-8 內容時，由參數傳入會崩潰（結束碼 101），由 stdin 傳入則誤報沒有提供 prompt。兩種來源都要印出說明編碼錯誤的訊息、以非 0 結束、不崩潰、不送請求；合法 UTF-8 與空輸入的行為不變。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd`（分支 `D-167-swe-ommd`，從 main 52b3d3c00 開，已建好）。

## 現況
- stdin：OMMD-WATCH 以部署版 v0.10.0-rc.6 實測，輸入位元組 `ff fe` 加 `hi`，得到 `ommd: --print requires a prompt …`，結束碼 2。
- 參數：依 qa 紀錄會崩潰；OMMD-WATCH 沒有重現（本機的 `timeout` 指令自己先拒絕這種參數）。

## 背景（以 main 讀碼核對）
路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/` 之下。
- `src/main.rs:111`：`preprocess_print_argv(std::env::args().collect())`。`std::env::args()` 遇到非 UTF-8 參數會 panic。**main.rs 已剛好 200 行，是上限，不能增加行數。**
- `src/commands/default.rs` 有 5 處 `io::stdin().read_to_string(&mut …)`，在第 104、255、261、334、396 行，都忽略錯誤。**函式 `run` 的行數有基準值，不能增加**，所以每處都要一行換一行。
- `src/setup.rs` 開頭是 `pub(crate) mod …;` 清單，依字母序。

## 修正範圍（6 個檔）
1. 新檔 `src/setup/utf8_input.rs`，檔頭註解寫明用途與 D-167：
   - `fn decode_args(args: impl Iterator<Item = std::ffi::OsString>) -> Result<Vec<String>, usize>`：逐一用 `into_string()` 轉換；失敗時回傳該參數的位置，執行檔名為 0，第一個參數為 1。
   - `pub(crate) fn argv() -> Vec<String>`：以 `std::env::args_os()` 呼叫 `decode_args`；失敗時 `eprintln!("ommd: argument {n} is not valid UTF-8")` 並 `std::process::exit(2)`。不要印出參數內容。
   - `pub(crate) fn read_stdin(buf: &mut String) -> std::io::Result<usize>`：呼叫 `std::io::stdin().read_to_string(buf)`；錯誤的 `kind()` 是 `InvalidData` 時，`eprintln!("ommd: stdin is not valid UTF-8")` 並 `exit(2)`；其他結果原樣回傳。
   - 檔尾 `#[cfg(test)] mod tests;`。
2. 新檔 `src/setup/utf8_input/tests.rs`：測 `decode_args`：全部合法（含中文）時內容不變；第 2 個參數不合法時回 `Err(2)`。用 `std::os::unix::ffi::OsStringExt` 的 `OsString::from_vec` 建立不合法的值，該測試加 `#[cfg(unix)]`。
3. `src/setup.rs`：清單加一行 `pub(crate) mod utf8_input; // D-167：…`，依字母序放在 `safe_mode_notice` 之後。
4. `src/main.rs:111`：`std::env::args().collect()` 換成 `setup::utf8_input::argv()`，行數不變。
5. `src/commands/default.rs`：5 處 `io::stdin().read_to_string(X)` 都換成 `crate::setup::utf8_input::read_stdin(X)`，其他文字不動。改完確認 `io::Read` 的 import 是否變成沒用到；它若是經 `use crate::*` 帶入就不用處理。
6. 新檔 `tests/d167_non_utf8_input.rs`，檔頭 `#![cfg(unix)]`：
   - 參考 `tests/d064_default_model.rs` 的 `start_stub`、`base_env` 寫精簡版；各測試檔不能互相 import。需要 `use std::io::{Read, Write};`。隔離條件：暫存 HOME 與 `current_dir`、`env_clear`、stub 只聽 127.0.0.1、隨機假憑證，另設 `OMMD_MODEL=d167-model`。
   - 以 stdin 傳入內容時：`stdin(Stdio::piped())`、`stdout`／`stderr` 都 `piped()`，`spawn` 後寫入位元組並 `drop` stdin，再 `wait_with_output()`。以參數傳入時 stdin 用 `Stdio::null()`。
   - `invalid_utf8_argument_is_reported`：參數 `-p` 加 `OsStr::from_bytes(b"\xff\xfe")` → 結束碼恰為 2、stderr 含 `argument 2 is not valid UTF-8`、不含 `panicked`、stub 沒收到任何請求。
   - `invalid_utf8_stdin_is_reported`：`-p`，stdin 為 `b"\xff\xfehi"` → 結束碼 2、stderr 含 `stdin is not valid UTF-8`、不含 `requires a prompt`、stub 沒收到任何請求。
   - `valid_utf8_stdin_still_works`：stdin 為 `你好` → 結束碼 0、stdout 含 `pong`、messages 請求內容含 `你好`。
   - `empty_stdin_still_requires_a_prompt`：stdin 為空 → 結束碼 2、stderr 含 `requires a prompt`。

## Steps
1. Read 上述要改的檔案段落與 `tests/d064_default_model.rs` 第 1～180 行。
2. 依修正範圍改檔。
3. commit 前逐項自查，每項寫出檔名與行號：`rg -n 'read_to_string' src/commands/default.rs` 已無結果；`wc -l src/main.rs` 仍為 200；`read_to_string`、`read`、`write_all` 等方法所屬的 trait 都已 import；測試檔每個斷言對照程式碼推演過一次。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd commit -m "D-167: 非 UTF-8 的參數與 stdin 改為明確報錯（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd show --stat HEAD` 確認只有上述 6 個檔。
6. 用 Edit 把本檔最後一行的待填標記換成：commit hash、lint 末行、Step 3 自查結果、**所有改動的清單（含交接單沒要求的改動）**、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend、不搬移既有檔案。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

REPLY-PENDING-D167
