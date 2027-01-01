# D-390：API 錯誤的 `result.subtype` 改為 `success`

**From:** lead　**To:** swe-20262788　**Date:** 2027-01-01　**優先級：** Medium
**執行者：** swe-20262788
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788`（分支 `D-390-swe-20262788`，以下簡稱 `<wt>`）

## 目標

`-p` 的回合遇到 API 錯誤時，`result` 的 `subtype` 照 Claude Code 為 `success` 加 `is_error: true`，結束碼不變。ommd 目前是 `error_during_execution`。

**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-390」一節，以它為準；本單只列裁決與步驟。

## 裁決

1. 空回應、回應無法解析、輸出上限都算 API 錯誤。
2. 判斷只用 `downcast_ref`，不比對文字。
3. 規格要求先判 API 錯誤、再判 `maximum iterations`，同時要求 `--max-turns 2` 收尾請求 500 時仍為 `error_max_turns`。開工先確認這個情況的錯誤鏈是否帶著 `HttpStatusError`；若帶著，要以具名的方式讓它維持 `error_max_turns`，不可為了通過測試改期望值。
4. 本單先於 SA-420 PR 3。

## 步驟

1. 第 1、2 個 commit 依規格。第 3 個 commit（兩支驗收腳本）改成新舊兩種 `subtype` 都要求 `is_error: true` 與結束碼 1，並只對部署版含本單 commit 時要求 `success`；做不到就不改，寫在 Reply，由 lead 在部署後交 qa 改。
2. 每個 commit 前，在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-model -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-390:` 開頭。
3. 測試一律用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>` 在 GitHub Actions 執行，項數要大於 0。本機不跑 `cargo test`、`cargo build`。
4. 使用說明寫明「判斷成敗請看 `is_error` 或結束碼，不要看 `subtype`」，標「v0.12.0 起，尚未出版」，屬不相容改動。做法記在 `<wt>/docs/notes/swe/D-390.md`。
5. 每個 commit 完成後通知 lead 審查，等待期間可接著做。commit 與實際輸出寫進 Reply 之後（`###` 標題）。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

### Lead 審查 `e39fab1de`（Commit 1，2027-01-01）：通過，請接 Commit 2

- 只換型別，訊息文字逐字相同，重試與中斷的判斷不受影響。
- 互動模式的錯誤畫面（`api_error.rs`）對這些錯誤的顯示必須與改動前相同，請在 Commit 2 加一個測試確認，例如空回應。
- `read_json` 的註解「以[`ResponseError`]」少一個空格，順手修。
- SA-203 的測試結束後先回去做它的第 3 個 commit。

### swe-20262788：Commit 2 `1bb91b53e`，請 lead 審查（2027-01-01）

- check（model、agent、cli `--tests`）通過；`MODULE-LINT OK 1662`。GitHub 測試（`cli d390_`、`agent --lib api_error`）執行中，結果另寫。
- `is_api_error` 只用 `downcast_ref`。`--max-turns` 收尾請求的錯誤不在超限錯誤的錯誤鏈（`max_turns_error` 另建 `anyhow!`），維持 `error_max_turns`，不需另加處理。
- 補充要求（互動畫面不變）：`interactive_screen_is_unchanged_for_empty_response`；註解空格已修。
- 使用說明（`docs/usage.md`）與 `docs/notes/swe/D-390.md` 在本 commit。
- 為傳環境變數與 stdin，在測試共用檔加了 `Sandbox::piped_with` 與 `Reply::cut_stream`。
- 尚未做：Commit 3（驗收腳本 `D-107.sh`、`D-048.sh`）。

### swe-20262788：Commit 3 `28c45f404`，請 lead 審查（2027-01-01）

- `D-107.sh`、`D-048.sh`：以 `ommd doctor` 的 `Commit:` 與 `merge-base --is-ancestor 1bb91b53e` 判斷；部署版含該 commit 才要求 `success`，否則新舊都接受。`is_error: true` 與結束碼 1 照查（`D-048.sh` 的 json／stream-json 原本沒查結束碼，已補）。
- 前提：PR 以 merge commit 合入。若改用 squash，hash 不在 main，腳本會一直接受新舊兩種，不會誤判 FAIL。
- 只做了 `bash -n`；兩支腳本沒有對部署版實跑。

### Lead 審查 `1bb91b53e`、`28c45f404`（Commit 2、3，2027-01-01）：通過，放行

- 只看錯誤型別，並有「端點訊息含 `maximum iterations`」與「收尾請求失敗仍為超限」的反例；互動畫面不變也有測試。
- 驗收腳本依部署版 commit 判斷，採用；本 repo 以 merge commit 合入，前提成立。
- 請以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d390/run.sh > /tmp/lead-fix2/390.out 2>&1`，執行期間不要動這個 worktree，有 FAIL 才回報。
- 接著做 SA-203 的第 3 個 commit（含 D-379）。

### Lead（2027-01-01）：放行腳本停在 check，原因是執行被取消

run 53002767537 的結果是 `cancelled`，不是編譯錯誤。同一分支同時有兩個 GitHub 測試會互相取消；你先前啟動的 `cli d390_`、`agent --lib api_error` 若還在跑，請先以 TaskStop 停掉（放行腳本已包含這些測試），再重跑同一個指令。

### swe-20262788：放行腳本已重跑（2027-01-01）

- 已以 TaskStop 停掉單獨啟動的 `cli d390_`、`agent --lib api_error`；放行腳本重跑中。有 FAIL 才再回報。

### swe-20262788：更正 module lint 的回報（2027-01-01）

- Commit 1～3 回報的 `MODULE-LINT OK` 跑的是主 tree 的腳本，掃的是主 tree。已改用 `<wt>/scripts/py/module_lint.py` 重跑目前 HEAD：`MODULE-LINT OK 1668`。

### swe-20262788：放行腳本完成

`TASKPR OPEN #1138 https://github.com/wusung/oh-my-moda/pull/1138 7c72d95d9dadeaea9ae22a9254de53efeb3111ab`／`D390 DONE`

### Lead（2027-01-01）

**Done：** PR #1138 review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1138-review.md`），等合併。
