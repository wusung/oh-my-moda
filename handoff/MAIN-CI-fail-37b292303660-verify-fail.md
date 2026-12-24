**Task ID:** MAIN-CI-fail-37b292303660（測試把已釋放的埠當成「連線被拒」，偶發失敗）
**From:** triage（wD:pF8）
**To:** swe（由推進器以 swe-fix-start.sh 指派）
**分類：** 實作缺陷（測試碼；產品行為正確）
**優先序：** 高。main CI 是紅的。
**Background:** main CI run 51464602194（37b292303）3910 項中 1 項失敗：`oh-my-moda-cli::sa341_http_hook failures_continue_by_default_and_block_on_request`。該測試由 9ec339f2d（SA-341）新增，寫法有競態。

`oh-my-moda/crates/oh-my-moda-cli/tests/sa341_http_hook.rs:80-83` 先綁定 `127.0.0.1:0` 取得埠號 `refused`，隨即釋放，再假設該埠一定拒絕連線。之後同一測試的 7 個案例並行，各自啟動綁 `:0` 的模型 stub，系統可能把同一個埠再配出去。

CI 紀錄中兩個案例同時失敗，與此相符：
- 「connect ECONNREFUSED」案例（:104）：設了 `onFailure: "block"`，工具仍執行，表示 hook 連線成功並拿到合法 JSON。
- 「HTTP 307」案例（:105）：主對話第一則回覆就是 `reply-2`。模型 stub 依序號回覆，第 1 則應是工具呼叫，表示第 1 個請求被別人用掉，也就是前一案例的 hook 請求。

**修正範圍（只改測試碼，不改產品碼）：**
1. `sa341_http_hook.rs`：「連線被拒」案例改用 `http://127.0.0.1:1/hook`，刪除 `refused` 的綁定與釋放。repo 已有同樣做法（`oh-my-moda-model/tests/d033_client_timeouts.rs:169`、`d106_default_retry.rs:133`）。`:0` 不會配到埠 1。
2. 下列位置也是「綁定、釋放、期待被拒」，一併改成埠 1：
   - `oh-my-moda-hooks/src/http/client/tests.rs`（約第 78 行的 `closed`）
   - `oh-my-moda-cli/src/commands/mcp/health/tests.rs:132`
   - `oh-my-moda-agent/tests/plugin_url_test.rs:85`
   - `oh-my-moda-cli/tests/sa012_output_format.rs:593`
   - `oh-my-moda-cli/tests/d151_support/mod.rs:316`：先看呼叫端；期待被拒才改，若用途是稍後自己監聽則不改，並在 Reply 註明。
3. 不得放寬斷言、不得加重試、不得把案例改成循序執行來掩蓋。

**驗收條件：**
- `rg -n 'refused' oh-my-moda/crates/oh-my-moda-cli/tests/sa341_http_hook.rs` 沒有先綁定再釋放的寫法。
- `cargo test -p oh-my-moda-cli --test sa341_http_hook` 12 項 0 失敗，連續 20 次都通過，貼出次數與結果。
- 第 2 點有改到的測試檔各跑一次，0 失敗。
- `cargo check --workspace --tests` 與 `python3 -I scripts/py/module_lint.py` 通過。
- `git diff main` 只有上述測試檔與流程要求的筆記。
- PR 的 CI build-test 為 success，且 `cargo test` 步驟不是 skipped。

**開 PR：** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-37b292303660`
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-37b292303660-triage.md`

## Reply
