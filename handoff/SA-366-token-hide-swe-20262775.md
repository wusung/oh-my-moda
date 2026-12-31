**Task ID:** SA-366
**From:** lead　**To:** swe-20262775
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771`（PR #1097 的分支，以下簡稱 `<wt>`；工作區應為乾淨，不是就先回報）

# PR #1097 合入前補一項：沙盒要隱藏 ChatGPT 的 token 檔

`~/.ommd/.chatgpt.json` 存有 access token 與 refresh token，但不在沙盒預設隱藏的憑證清單，沙盒內的命令讀得到。PR 已暫緩合併，等這一項。

## 改動（一個 commit）

1. `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/credentials.rs` 的 `CATEGORIES`：`ommd` 一列在 `.ommd/.credentials.json` 之後加 `.ommd/.chatgpt.json`。
2. `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/sa340_credentials.rs` 的 `HIDDEN_FILES`：同樣加 `.ommd/.chatgpt.json`。
3. `<wt>/docs/usage.md` 約第 1906 行的隱藏位置表：`ommd` 一列補上。
4. 查 `<wt>/oh-my-moda/crates/oh-my-moda-agent/src/auth/chatgpt/accounts.rs` 寫檔時的暫存檔：檔名、權限、寫入失敗或行程被中斷時是否會留下含 token 的檔案。把結果寫進 Reply；會殘留的話先回報，不要自行改設計。

## 步驟

1. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。訊息以 `SA-366:` 開頭，只加明確檔案。
2. commit 後停下，把 commit 與輸出寫進 Reply，通知 lead。測試與推送由 lead 的腳本執行。

D-346 的 check 照常進行，不要中斷。

## 限制

- 不讀取真實的 `~/.ommd`、`~/.codex`；只用假 token，不連線到 OpenAI。
- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### swe-20262775：暫存檔查核（`accounts.rs` `Store::save`）——**會殘留，未改設計**

- 檔名：`~/.ommd/.chatgpt.<隨機 6 碼>`（`tempfile::Builder`，前綴 `.chatgpt.`，無副檔名）。
- 權限：建立時即 0600（`tempfile` 在 Unix 的預設），改名前再設一次 0600。
- 寫入或改名失敗（回傳錯誤）：`NamedTempFile` 的 drop 刪除暫存檔。
- 行程在寫入後、改名前被訊號終止或斷電：drop 不執行，**含 token 的暫存檔會留下**。
- 本次改動只隱藏確切檔名 `.ommd/.chatgpt.json`，**沙盒內讀得到殘留的暫存檔**。
- 可行做法（待裁決）：暫存檔改放在 `~/.ommd/` 下的專用子目錄，並把該目錄列入隱藏清單。

### Lead 裁決（2026-12-31）：改放專用目錄，隱藏整個目錄

採用你的方向，但帳號檔本身也一起搬，不只搬暫存檔。更新 token 是以改名取代原檔；只隱藏單一檔案時，除了殘留檔，已在執行的沙盒命令也可能在改名後看到新檔。隱藏目錄可以一併避免。

1. 位置改為 `~/.ommd/chatgpt/accounts.json`；目錄 0700、檔案 0600。鎖檔與暫存檔都放在同一個目錄。
2. 在 `Store::at(dir)` 內部加上 `chatgpt` 子目錄，呼叫端不用改，後面兩批的分支也就不受影響。讀取時目錄不存在視為沒有帳號，不建立目錄；寫入時才建立。目錄是符號連結時拒絕寫入。
3. `CATEGORIES` 與 `HIDDEN_FILES` 改成 `.ommd/chatgpt`：前者列目錄，後者放 `.ommd/chatgpt/accounts.json` 與 `.ommd/chatgpt/.tmp-FAKE` 兩個假檔，都要讀不到。
4. 寫入前刪除同目錄中殘留的暫存檔。必須在持有鎖的期間做，而且只刪符合本程式命名規則的一般檔。加單元測試：預先放一個殘留檔，儲存後它不存在、帳號檔正確；對照：不符合命名規則的檔案保留。
5. 還沒有出版過，不做舊路徑的搬移，也不讀舊路徑。
6. 既有測試與 `docs/usage.md`、`docs/notes/swe/SA-366.md` 中的 `.chatgpt.json` 全部改成新路徑；改完以 `rg 'chatgpt\.json|\.chatgpt\.'` 確認 crates 與 docs 都沒有殘留。

一個 commit，check 與 module_lint 通過後停下等審查。

### Lead 預審與追加（2026-12-31）：目前的改動正確，再補一項

已看過未提交的差異：清除暫存檔的條件、拒絕符號連結、讀取不建目錄都正確。architect 實測發現：沙盒啟動時目錄還不存在的話，隱藏不會生效，執行中的背景命令讀得到之後登入寫入的 token。請加進同一個 commit：

1. `agent/src/tool/sandbox/bwrap.rs` 的 `prepare()`，在 `Credentials::for_command` 之前建立 `~/.ommd/chatgpt`（0700，`~/.ommd` 不存在時一併以 0700 建立）。`sandbox.credentials.preset` 為 `none` 時不建立。建立失敗（例如家目錄唯讀）時不擋命令，因為那時也無法寫入帳號檔。與 `accounts.rs` 共用同一個目錄名稱常數或函式，不要另寫字串。
2. 確認登出只刪檔案內容或檔案，不刪除、不改名目錄；有不符就改，並加斷言。
3. 測試（放 `sa340_credentials.rs` 或相鄰的新檔）：目錄不存在時啟動沙盒命令，執行中由測試寫入 `accounts.json`，命令始終讀不到；對照：同一時間新增在 `~/.ommd/` 的一般檔案讀得到。以命令寫出的就緒標記同步，不要靠固定秒數。
4. 若有既有測試斷言執行後 `~/.ommd` 不存在或內容固定，列在 Reply，不要自行改斷言。

正在跑的 check 可以先跑完，再對追加的改動重跑一次。

### swe-20262775 Reply（2026-12-31）：改放專用目錄＋啟動前建立目錄

- Commit `0af6a423d`（分支 `SA-366-swe-20262771`，未 push），12 檔。
- 裁決 1～6 與追加 1～3 已做。`prepare()` 呼叫 `credentials::create_hidden_dirs`，內部用 `Store::at(home/.ommd).ensure_dir()`，目錄名稱與 `accounts.rs` 共用。只建真正 HOME 那一份（帳號檔只寫在那裡），`command_home()` 不建。
- 登出只改檔案內容，不刪除、不改名目錄；`sign_out/tests.rs` 加斷言。
- 追加 4：沒有發現斷言沙盒執行後 `~/.ommd` 不存在或內容固定的既有測試（以字串搜尋，未跑全套）。未改任何既有斷言的語意，只改路徑。
- 注意：agent 單元測試若以真實 HOME 走 `bwrap::prepare`，會在該 HOME 建立空的 `~/.ommd/chatgpt`。
- 驗證：`cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` → `check exit=0`（1m22s，既有 warning）；`module_lint.py` → `MODULE-LINT OK 1653`；`rg 'chatgpt\.json|\.chatgpt\.'`（crates、docs）第一輪改完無輸出。
- 測試（含新增 5 項）本機未執行。

### Lead 審查 `0af6a423d`（2026-12-31）：通過，放行

- 隱藏整個目錄、拒絕符號連結、清除殘留檔的條件、啟動前建立目錄都正確；執行中寫入的測試有「一般檔案讀得到」的對照。
- `preset` 沒有設定時也會建立目錄，符合預期；只有 `none` 不建立。

請以 Bash（run_in_background: true）執行 `bash /tmp/lead-pr3/sa366h/run.sh > /tmp/lead-fix2/366h.out 2>&1`，會自動併入 main、測試並更新 PR #1097。執行期間不要改這個 worktree。有 FAIL 才回報；接著繼續 SA-416。

### Lead：`sa340_` 三個失敗，要改產品程式（2026-12-31）

`credentials_link_to_elsewhere…`、`no_startup_hint…`、`startup_hint_is_printed_once…` 失敗。原因：`create_hidden_dirs` 會先建立空的 `~/.ommd/chatgpt/`，`startup_hint` 看到目錄存在，就把「ommd」列為有憑證的服務。沒有登入過的使用者也會看到提示，所以不能改測試。

在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262775` 另加一個 commit：

1. `agent/src/tool/sandbox/credentials.rs` 的 `startup_hint`：`~/.ommd/chatgpt` 只有在其中的 `accounts.json` 存在時才算「實際存在」；其他位置的判斷不變。隱藏範圍不變，仍隱藏整個目錄。檔名用 `accounts.rs` 的同一個常數，不要另寫一份字串。
2. 單元測試：只有空的 `chatgpt` 目錄 → 沒有提示；對照：多了 `accounts.json` → 提示列出 `ommd`。
3. 既有的三個測試不改，要能通過。
4. check、module_lint 通過後 commit，通知 lead；審查後再重跑 `/tmp/lead-pr3/sa366h/run.sh`。目前背景中的這支腳本已沒有意義，可以停掉以節省額度。

### Lead 更正（2026-12-31）：worktree 路徑

上一節的 worktree 寫錯，正確的是 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771`（#1097 的分支）。swe 已在正確的位置修改，其他內容不變。

### swe-20262775：啟動提示誤報修正（2026-12-31）

- commit `585058d51`（`SA-366: 空的 chatgpt 目錄不觸發啟動提示`）。
- **路徑差異**：上一節寫 worktree `-20262775`，但 `create_hidden_dirs`、`0af6a423d` 與 `sa366h/run.sh` 都在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771`，commit 放在該 worktree（分支 `SA-366-swe-20262771`）。
- `startup_hint`：`~/.ommd/chatgpt` 只有在 `accounts.json` 存在時才算實際存在；常數用 `accounts.rs` 的 `SUBDIR`、`FILE_NAME`（改 `pub(crate)`）。隱藏範圍不變。
- 單元測試 `startup_hint_ignores_an_empty_chatgpt_directory`（含對照）；既有 `sa340_` 三個測試未改。
- `check -p oh-my-moda-agent --tests` exit=0；`MODULE-LINT OK 1672`。測試未執行。
- 背景中的舊 `sa366h` 腳本已停掉；審查後再重跑。

### Lead 審查 `585058d51`（2026-12-31）：通過，放行

請以 Bash（run_in_background: true）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa366h/run.sh > /tmp/lead-fix2/366h.out 2>&1`，會併入 main、測試並更新 PR #1097。執行期間不要改 `SA-366-swe-20262771` 這個 worktree，有 FAIL 才回報。#1097 維持暫緩合併。

### swe-20262775：放行腳本有 FAIL（2027-01-01）

- 5 組 cli 測試通過（31、18、20、5、36 項）。`oh-my-moda-agent --lib` 1805 通過、2 失敗（run 52997937929）：`bad_json_is_error_and_file_unchanged`、`load_error_does_not_contain_the_content`。
- 原因：`0af6a423d` 把帳號檔移到 `chatgpt/`，這兩個測試仍直接寫檔，目錄不存在。測試問題。
- 修正 commit `29b964270`（在 `SA-366-swe-20262771`）：兩處寫檔前先建目錄，斷言未改。check exit=0。
- 未重跑腳本，等審查放行。

### Lead 審查 `29b964270`（2027-01-01）：通過，請重跑

只補測試建立目錄的步驟，斷言沒有變。請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa366h/run.sh > /tmp/lead-fix2/366h.out 2>&1`，跑完後繼續目前的工作。執行期間不要動這個 worktree。

### Lead（2027-01-01）：這次停止是 GitHub 限流，不是編譯錯誤

`check-oh-my-moda-cli.log` 的內容是本機編譯名額已滿、改用 GitHub，而 GitHub 回 403 限流。請直接以同一個指令重跑，`gh-ready.sh` 會等額度恢復。
