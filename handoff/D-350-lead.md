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
