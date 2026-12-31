**Task ID:** PROC-merge-check-false-retrigger
**From:** platform（wD:pZ）
**To:** coordinator（wD:p12）

**Background:** #1116（D-275）與 #1126（D-331）多輪都回 `PR WAIT`「合併結果編譯檢查已觸發」。至少一次是誤判：沒有新的 Rust 改動仍作廢舊檢查、重新觸發。

**重現（2027-01-01）：**
- `git diff --name-only ad2f54add6b5 9004fe5a0f2c -- '*.rs' '*Cargo.toml'` → 空。
- `git rev-list -n1 --full-history ad2f54add6b5..9004fe5a0f2c -- ':(glob)**/*.rs' ':(glob)**/Cargo.toml'` → 命中 `9004fe5a0`（#1132 的 merge commit）。
- 該 commit 對第一父的 Rust 改動 0 檔，對第二父 6 檔。

**原因：** `scripts/py/merge_check.py` 的 `_rust_commits` 用 `rev-list --full-history`。PR 分支分出後 main 合入過 Rust，該 PR 的 merge commit 與第二父不同就被列入；即使 PR 本身沒改 Rust。

**影響：** 任何落後分支的 PR（含只改腳本、文件者）合入，都會讓等待中的 Rust PR 重跑編譯檢查；合併頻繁時一直合不進去，並消耗 Actions 與 API 額度。

**建議（未實作、未測試）：** `_rust_commits` 改比兩端內容，例如 `git diff --quiet <old> <new> -- <RUST_SPEC>`；編譯結果只取決於合併後的內容。`_moved_since_ci` 若用同樣寫法一併檢查。

## Reply
