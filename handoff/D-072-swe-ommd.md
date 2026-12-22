# D-072 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-22
**Task:** D-072（defect，Low，v0.9.0）：`ommd attach` 跟隨背景會話輸出時提示「Ctrl-C detaches」，但沒有 SIGINT 處理。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-072-swe-ommd`（分支 `D-072-swe-ommd`，從 main 212de29b2 開，已建好）。

## 背景（OMMD-WATCH 以 main 212de29b2 讀碼核對，未實測）
下列路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-072-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/` 之下。
- `commands/background/attach.rs`：`run()`（:10）呼叫 `follow_log()`（:42）跟隨 log；背景程序結束後，`run()` 以 `ommd --resume` 開啟對話。
- 背景會話以 setsid 脫離終端（`commands/background/process.rs:43` 註解），所以 Ctrl-C 只會結束 attach 程序，不影響會話。缺口是：沒有印脫離訊息，且以訊號終止、不是正常結束。
- SIGINT 攔截的既有寫法：`commands/auth/login.rs:286-320`（`AtomicBool`＋`libc::sigaction`，用完還原舊處置）。

## 修正範圍
1. `attach.rs`：`follow_log` 期間攔截 SIGINT。收到後停止跟隨、還原 SIGINT 處置，stderr 印一行：`[detached from session <short_id>; it is still running. Reattach with: ommd attach <short_id>]`，以 exit code 0 結束，**不要**接著開 `--resume`。
2. 背景程序自行結束時，行為不變：先還原 SIGINT 處置，再照舊開 `--resume`。
3. `follow_log` 增加參數 `interrupted: impl Fn() -> bool`，回傳可分辨「會話結束」與「使用者脫離」的列舉，讓測試不必送真的訊號。
4. SIGINT 攔截只在 Unix 編譯（`#[cfg(unix)]`）；非 Unix 維持原行為，且必須能編譯。
5. 測試放新檔 `commands/background/attach/tests.rs`，`attach.rs` 只加 `#[cfg(test)] mod tests;`。

## 驗收條件
1. 測試：`alive` 為 true、`interrupted` 為 true 時，`follow_log` 回傳「脫離」且會返回（不會無限迴圈）。
2. 測試：`alive` 為 false 時，回傳「會話結束」。
3. log 檔不存在時不 panic，視為「會話結束」（維持原行為：繼續開 `--resume`）。
4. commit 只含 `attach.rs` 與 `attach/tests.rs`，不新增依賴。

## Steps
1. Read `attach.rs` 全檔與 `commands/auth/login.rs` 280-325 行。
2. 修改 `attach.rs`、新增測試檔。注意測試執行時的行為：每個 `unwrap()` 的值都要確定存在，迴圈都要確定會結束。
3. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-072-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-072-swe-ommd add oh-my-moda/crates/oh-my-moda-cli/src/commands/background && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-072-swe-ommd commit -m "D-072: attach 收到 Ctrl-C 時脫離並印訊息（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-072-swe-ommd show --stat HEAD` 確認只有兩個檔。
5. 用 Edit 把本檔最後一行 `REPLY-PENDING-D072` 換成：commit hash、lint 末行、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

Done（試跑，成果不進系統：未 push、未開 PR、未寫合併單、未改 backlog/changelog、未通知 lead/platform）。

- Commit（修正後）：9923b491473954ae598e7983c945942876aaedf7（先前的 137e9fbc0436dc647872694a2d83e2fafe28b788 已由本 commit 取代，非 amend，而是新增 commit）
- Lint 末行：MODULE-LINT OK 521
- 所有步驟均已完成。

修正說明（OMMD-WATCH cargo check 失敗）：
1. `attach/tests.rs`：測試中 `alive` 閉包原本對 `alive_calls` 做 `+= 1`，但 `follow_log` 的 `alive` 參數簽章是 `impl Fn()`（不可變捕獲），編譯失敗。改用 `std::sync::atomic::AtomicUsize` 以 `fetch_add` 計數，保留 `Fn` 簽章不放寬，斷言未刪除（仍斷言 `alive` 呼叫次數為 0，即不無限迴圈）。
2. 以 `git mv` 將 `attach/mod.rs` 搬回 `attach.rs`（內容不變），使 `attach.rs` 直接搭配 `attach/tests.rs`，交接單範圍僅含 `attach.rs` 與 `attach/tests.rs`；未新增依賴。cargo 編譯未自行執行（由 OMMD-WATCH 代跑）。

變更摘要：
1. `attach.rs`：`run()` 在 `follow_log` 前後安裝／還原 SIGINT 處置；`follow_log` 新增 `interrupted: impl Fn() -> bool` 參數並回傳 `FollowResult`（SessionEnded / UserDetached）；收到 Ctrl-C 時 stderr 印 `[detached from session <short_id>; it is still running. Reattach with: ommd attach <short_id>]` 並以 exit code 0 結束，不接 `--resume`。背景程序自行結束時行為不變（先還原 SIGINT，再 `--resume`）。SIGINT 邏輯以 `#[cfg(unix)]` 門檻保護，非 Unix 維持原行為。
2. `attach/tests.rs`：三個測試分別驗證 interrupted=true 時回傳 UserDetached 且不無限迴圈（alive 呼叫 0 次）、alive=false 時回傳 SessionEnded、log 檔不存在時不 panic 視為 SessionEnded。

REPLY-DONE-D072
