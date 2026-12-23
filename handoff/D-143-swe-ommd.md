# D-143 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-143（defect，Low）：`ommd update` 下載中按 Ctrl+C 或程序被強制結束時，留下 `.ommd-update-<pid>.new.tmp`，之後的更新也不會清掉。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd`（分支 `D-143-swe-ommd`，從 main 1fa2c3396 開，已建好）。

## 需求
- 更新期間收到 SIGINT：刪除自己的暫存檔，現行執行檔不變，結束碼 130。
- 更新開始時，清除執行檔同目錄中「檔名符合本程式格式、且 PID 已不存在」的舊暫存檔。不動其他檔案，也不動仍在執行的另一個更新的暫存檔。
- 清除失敗（例如沒有權限）時略過，不影響更新。

## 背景（OMMD-WATCH 以 main 1fa2c3396 讀碼核對）
crate 目錄是 `/home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/`（注意路徑含 `oh-my-moda/crates/`），以下路徑都相對於它。
- `src/commands/update/replace.rs`：`TempFile::beside` 產生檔名 `.ommd-update-<pid>.<kind>.tmp`，`kind` 只有 `new` 與 `prev`；`Drop` 會刪檔，但預設的 SIGINT 直接結束程序，`Drop` 不會執行。
- `src/commands/update.rs` 的 `run()`（約 113 行）呼叫 `update_exe`。
- `src/commands/background/process.rs:13` 已有 `pub(crate) fn alive(pid: i32) -> bool`（EPERM 也算存在）。沿用它，不要另寫一份。
- `tests/d123_update.rs`：已有假發佈端 `serve(version, sha, delivery)`、`Sandbox`、`Delivery::Slow`（全程約 11 秒）、`assert_untouched()`（檢查執行檔未變且目錄內只剩 `ommd`）。

## 修正範圍（6 個檔）
1. `src/commands/background/mod.rs`：`mod process;` 改為 `pub(crate) mod process;`。
2. `src/commands/update/replace.rs`：
   - 新增 `#[cfg(unix)] pub(super) fn remove_stale_temps(exe: &Path)`：列出 `exe` 的上層目錄，對每個一般檔案（`file_type()` 是檔案，不含目錄與 symlink）解析檔名，符合格式且 `!alive(pid)` 時刪除。所有錯誤都忽略。
   - 解析檔名獨立成小函式 `fn temp_owner(name: &str) -> Option<i32>`：去掉前綴 `.ommd-update-` 與後綴 `.tmp`，剩下的以 `.` 分成兩段；第一段必須全是 ASCII 數字且能轉成大於 0 的 `i32`，第二段必須是 `new` 或 `prev`；否則回傳 `None`。
   - 前綴與後綴定義成常數，`TempFile::beside` 也改用同一組常數，避免日後不一致。
   - `#[cfg(not(unix))]` 版本是空函式：該平台的 `alive` 一律回傳 `false`，會誤刪執行中的更新，請在註解寫明這個原因。
3. `src/commands/update.rs` 的 `run()`：取得 `exe` 之後先呼叫 `remove_stale_temps(&exe)`，再執行更新，並用 `tokio::select!` 同時等 SIGINT：
   - 用 `biased;`，`update_exe(…)` 的分支放前面，`Ok(()) = tokio::signal::ctrl_c()` 放後面。這樣替換已完成時會回報完成，不會誤報取消。
   - SIGINT 分支只回傳「已取消」（例如讓整個 `select!` 的值是 `Option<Result<Outcome, UpdateError>>`，取消為 `None`），**在 `select!` 結束後**才印訊息並 `process::exit(130)`。`process::exit` 不會執行 `Drop`，所以必須先讓 `update_exe` 的 future 被丟棄，暫存檔才會刪除。請用一行註解寫明這個順序的原因。
   - stderr 訊息：`ommd update: 已取消；現行安裝未變更。`
   - `update_exe` 的參數與回傳值不變（單元測試直接呼叫它）。
4. `src/commands/update/replace/tests.rs`：加一個測試，在 `fixture()` 的目錄建立下列檔案，呼叫 `remove_stale_temps` 後逐一斷言：
   - 應刪除：`.ommd-update-999999999.new.tmp`、`.ommd-update-999999999.prev.tmp`（PID 超過 Linux 上限，必不存在）。
   - 應保留：`.ommd-update-<本測試程序的 PID>.new.tmp`、`.ommd-update-1.new.tmp`、`.ommd-update-0.new.tmp`、`.ommd-update-abc.new.tmp`、`.ommd-update-999999999.other.tmp`、`.ommd-update-999999999.new.tmp.bak`、`ommd`。
5. `tests/d123_update.rs`：檔尾加三個測試與需要的輔助函式，既有測試不動。共同做法：以 `Delivery::Slow` 的發佈端、`spawn()` 啟動更新（stdout、stderr 設為 `Stdio::null()`），再輪詢（每 20 ms，最多 10 秒，逾時 panic）直到沙盒目錄出現檔名含子程序 PID 的 `.new.tmp`。
   - **SIGINT：** `libc::kill(pid, libc::SIGINT)` 後 `wait()`；結束碼是 `Some(130)`；`assert_untouched()`。
   - **SIGKILL 後下一次更新會清掉：** `child.kill()` 後**一定要 `wait()`**（未回收的子程序仍算存在）；先斷言暫存檔還在；再以「版本與目前相同」的發佈端執行一次 `update`（參考 `same_version_is_up_to_date`），成功後 `assert_untouched()`。
   - **不刪執行中的更新：** 第一個更新下載中，用同版本發佈端再執行一次 `update`；斷言第一個的暫存檔仍在；最後 `kill()` 加 `wait()` 收掉第一個。
   - 斷言失敗時也不能留下子程序：把子程序包在小 struct 裡，在 `Drop` 中 `kill()` 加 `wait()`。
6. `/home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd/docs/usage.md`「ommd update / ommd upgrade 指令（SA-092）」一節（約 721 行，是根目錄 `docs/` 下 2800 多行的那份）：在「以套件管理器安裝時…」之前加一項：下載中按 Ctrl+C 會取消更新、刪除暫存檔，結束碼 130；先前被強制結束而留下的暫存檔，會在下一次更新時清除。

## Steps
1. Read 上述各檔的相關段落；`tests/d123_update.rs` 要讀完整份。
2. 依修正範圍改檔。既有檔一律用 Edit，不要用 Write 重寫。
3. commit 前逐項自查，每項寫出檔名與行號：`process::exit(130)` 在 `select!` 之外；每個用到的名稱都已 import（`replace.rs` 的 `alive`、測試的 `libc`）；`assert!` 訊息若含大括號已跳脫；三個整合測試從第一行起逐行推演過（檔案何時出現、何時消失、子程序都有 `wait()`）。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit；不要調高基準。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd add oh-my-moda/crates docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd diff --cached --stat`，確認只有上述 6 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-143-swe-ommd commit -m "D-143: 更新取消時刪除暫存檔，並清除先前留下的暫存檔（試跑）"`。
6. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、lint 末行、`--stat` 完整輸出、Step 3 自查結果、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd（含 `ommd update`）：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不搬移、不改名既有檔案；不做 D-126（簽章驗證）的內容。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## 續做說明（OMMD-WATCH，2026-12-23 12:25）
上一個 session 因模型端點中斷而停下。worktree 內有未 commit 的改動，**不要還原，接著做**：
- 修正範圍 1（`background/mod.rs`）完成。
- 修正範圍 2、3 已寫，但要先改正下列問題。
- 修正範圍 4、5、6（兩個測試檔、`docs/usage.md`）還沒做。

要改正的問題：
1. `replace.rs` 的 `remove_stale_temps`，**編譯錯誤**：`exe.parent()` 回傳 `Option`，`let Ok(dir) = …` 要改成 `let Some(dir) = …`。
2. 同一函式，**編譯錯誤**：`entry.file_name().to_str()` 借用了立即被釋放的暫時值。先寫 `let name = entry.file_name();`，再寫 `let Some(pid) = name.to_str().and_then(temp_owner) else { continue };`。
3. 同一函式：變數 `metadata` 實際是檔案類型，改名 `file_type`。註解「`exe` 必須是一個一般檔案」不正確，改成「只處理一般檔案，略過目錄與 symlink」。
4. `temp_owner`：加 `#[cfg(unix)]`（只有 unix 版本使用）。註解寫「回傳 PID 與 kind」，實際只回傳 PID，請改正。
5. `update.rs` 的 `run()`：取不到執行檔路徑時，原本會印出錯誤原因，現在沒有了。改用 `match std::env::current_exe()`，在 `Err(e)` 分支印 `ommd update: 更新失敗：{e}；現行安裝未變更。` 並以結束碼 1 結束（`{e}` 用 `UpdateError::from(e)`，文字才與原本相同）。

讀檔方式：`docs/usage.md` 有 3000 多行，只讀 720-740 行（帶 offset 與 limit），不要整份讀，否則對話額度會用完。不需要用待辦清單工具。

完成後照原 Steps 3～6 自查、lint、commit、填 Reply。

## Reply

REPLY-PENDING
