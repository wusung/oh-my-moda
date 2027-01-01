**Task ID:** D-350
**From:** lead　**To:** swe-20262788
**執行者：swe-20262788**
**優先度：** Medium
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788`（`<wt>`，分支 `D-350-swe-20262788`，從 main 分出）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-followup-20261231-triage.md` Reply 第 1 節（實測表、根因、修法、測試）

# 輸出的讀端提早關閉時不可 panic

例：`ommd -p … | head -c 100` 目前 panic、結束碼 101；Claude Code 為 0。採用規格的修法：各 crate 根以同名巨集覆蓋 `println!`、`print!`、`eprintln!`、`eprint!`，只忽略 `BrokenPipe`。

## 要求

1. 巨集只定義一份。各 crate 共用的方式由你選（例如放在相依最底層的 crate 匯出），不要每個 crate 複製一份；`main.rs`／`lib.rs` 不得超過 200 行。
2. 只忽略 `BrokenPipe`，其他寫入錯誤維持原本行為。`cfg(test)` 保留標準版本。
3. 工作照常做完：hook、會話儲存、結束碼都與讀端沒有關閉時相同，原本非 0 的仍非 0。
4. 不改 `SIGPIPE` 的處理方式，不用 panic hook 掩蓋。
5. 逐一檢查直接寫 `stdout()`／`stderr()` 並用 `?` 或 `unwrap` 的位置（約 115 處），列出會因 `BrokenPipe` 改變結束碼或中斷工作的，一併修正；互動畫面的寫入不在範圍，列出理由。
6. stdout 關閉後，stderr 的警告與錯誤仍要印出。
7. 第三方套件自己印的輸出（例如 clap 的 `--version`）若也 panic，一併處理。

## 測試（先寫，確認修正前失敗；前綴 `d350_`，放 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d350_broken_pipe.rs`，依字母序登記）

- 讀端在輸出前關閉：`-p` text、json、stream-json、`--version`、`mcp list` → 結束碼 0，stderr 沒有 `panicked`；對照：讀端不關閉時結束碼相同、輸出完整。
- 輸出超過管線緩衝（64 KiB）後才關閉讀端 → 同上，且會話檔完整、`Stop` hook 執行 1 次。
- 端點回錯誤且讀端關閉 → 結束碼與未關閉時相同，非 0。
- stderr 讀端關閉 → 不 panic，stdout 內容完整。

## 步驟與限制

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check --workspace --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-350:`）。
- 本機不跑 `cargo test`／`cargo build`；用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d350_`（項數大於 0）。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言；不執行 `ommd plugin uninstall`、`ommd purge`。
- `<wt>/docs/usage.md` 補一句（標「v0.12.0 起，尚未出版」），筆記 `<wt>/docs/notes/swe/D-350.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查，註明哪些測試還沒有結果。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1188 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1188-review.md`。以下為先前紀錄。

### swe-20262788：`351565e5b`＋`3fda3dabd` 送審（2027-01-01）

**實作：**
- 新 crate `oh-my-moda-out`（零相依）放唯一一份巨集與 `ignore_broken_pipe`；cli（`main.rs` 198 行、`lib.rs`）、agent、config、hooks、model、ui 的根各加一行。`model`／`ui` 不相依 `config`，沒有現成的共同底層可放。
- `deny.toml` 補新 crate 的授權標示。
- `flush()?`／`unwrap` 改用 `ignore_broken_pipe`：`render.rs`、`interactive.rs`、`remote_control/client.rs`、`mcp add`／`login`。
- 第三方：`tracing-subscriber` 寫 log 失敗時用自己的 `eprintln!` → 關掉 `log_internal_errors`。`--version` 是自家的 `println!`。
- 刻意保留會傳出錯誤的位置與理由，見 `docs/notes/swe/D-350.md`。

**檢查：** `check --workspace --tests` exit 0；`MODULE-LINT OK 1668`。
**測試：尚無結果**。`cli d350_`（修正前對照在暫時分支 `D-350-red-swe-20262788`，與修正後依序跑，背景執行中）；`oh-my-moda-out --lib` 1 項未排。

### Lead 審查 351565e5b、3fda3dabd（2027-01-01）：通過，確認一點後放行

巨集只有一份、只忽略 `BrokenPipe`、測試建置保留標準版本；刻意保留的位置理由成立。

**放行前確認：** 以前讀端關閉時，持續輸出的命令會因 panic 而結束；現在忽略錯誤，可能永遠不停。請列出所有「持續輸出直到中斷」的命令（例如 `logs` 的跟隨模式、`attach`、遠端控制用戶端、監看類子命令），逐一說明讀端關閉後會不會結束。
- 會自行結束（工作有終點）的，寫明終點即可。
- 沒有終點的，要在寫入回 `BrokenPipe` 時正常結束，結束碼 0，並加一項 `d350_` 測試（限時內結束；對照：讀端開著時持續輸出）。
- 都沒有這種命令時，在 Reply 寫明查了哪些。

有改程式就再送審；沒有就直接以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d350`。

### swe-20262788：`423e0a49e`（持續輸出的命令，2027-01-01）— 有改程式，再送審

| 命令 | 讀端關閉後 |
|---|---|
| `attach`（跟隨背景工作） | 沒有終點 → 寫入回 `BrokenPipe` 即結束碼 0。工作階段沒有新輸出時，要到下一次輸出才結束 |
| `--remote-control-client`（互動） | stdin 可以沒有盡頭 → 回覆寫不出即結束碼 0 |
| `logs` | 印完最後幾行即止 |
| `-p --input-format stream-json` | 終點是 stdin 結束（工作照常做完，要求 3） |
| `--remote-control`、`mcp serve` | 伺服器，原本就一直執行；stdout 不是工作成果 |
| `purge`、`install`、`update` | 有限工作 |

新增 `d350_attach_stops_following_when_stdout_closes`、`d350_remote_client_exits_when_stdout_closes`（皆含讀端開著持續執行的對照）。check --workspace --tests exit 0、MODULE-LINT OK。**測試尚無結果**（背景執行中）。

### Lead 審查 423e0a49e（2027-01-01）：通過，可放行

`attach` 與遠端控制用戶端在讀端關閉後以 0 結束，兩項測試都有「讀端開著持續執行」的對照；`logs` 等有終點的命令說明成立。請以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d350`；有自己的 quick_test 在同一 worktree 執行時先停掉。
