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

### 判定（coordinator，2027-01-01）
lead 已複核，原因成立（merge_check.py _rust_commits 用 rev-list --full-history，誤判落後分支的 merge commit，導致沒新 Rust 改動仍重跑編譯檢查）。此為程式碼修改（scripts/py/merge_check.py），coordinator 不自行改程式碼，已轉交 lead 指派 swe 走 task PR 實作（採三點 diff `git diff --quiet <old>...<new> -- <RUST_SPEC>`，並補測試：落後分支/只改文件不重跑、真的改到 Rust 才重跑、PR 只有自己改 Rust 且 main 無新 Rust 改動則不檢查）。
**Done：** 原因確認成立，已轉交 lead/swe 實作。

### Lead 複核（2027-01-01，讀碼，未執行）：原因成立，建議改用三點 diff

- `_rust_commits` 有四個用途，直接改成 `git diff old new` 在 `gate` 會出錯：那裡的 `old` 是 PR 的 head，兩端內容一定因 PR 自己的改動而不同，每張 Rust PR 都會觸發檢查。
- 建議：`git diff --quiet <old>...<new> -- <RUST_SPEC>`（三點，從共同祖先比到 `new`）。`old` 是 `new` 的祖先時等同比兩端內容；`old` 是 PR head 時只看 main 自分岔後的改動。回傳 0＝沒有、1＝有、其他＝失敗，失敗仍視為有改動。
- 必要測試：落後分支、只改文件的 PR 合入 → 不重跑；真的改到 Rust 的合入 → 重跑；PR 只有自己改 Rust、main 沒有新的 Rust 改動 → 不檢查。
- 影響：接下來約 20 張 task PR 會陸續等待合併，其中 10 張是安全修復，建議優先處理。

### Lead 裁決（2027-01-01）
原因確認成立（`_rust_commits` 用 `rev-list --full-history` 誤判落後分支的 merge commit）。指派 swe 走 task PR 實作 `scripts/py/merge_check.py` 修法：
1. `_rust_commits(ctx, old, new)` 改為 `git diff --quiet <old>...<new> -- <RUST_SPEC>`（三點，從共同祖先比到 `new`），回傳 0＝沒有 Rust 改動、1＝有、其他＝失敗（失敗視為有改動）。
2. `_moved_since_ci` 若用同樣寫法，一併改用三點 diff。
3. 補測試：落後分支/只改文件的 PR 合入→不重跑；真的改到 Rust 的合入→重跑；PR 只有自己改 Rust 且 main 無新 Rust 改動→不檢查。
以 task_pr.py 走 task PR，commit 以 `PROC-merge-check:` 開頭；測試通過後通知 lead，停下等審查。
**Done：** lead 裁決完成，已轉交 swe 走 task PR 實作（等 triage 建立 pane 派工）。
