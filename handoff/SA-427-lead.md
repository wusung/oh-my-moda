**Task ID:** SA-427
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next3-20261231-triage.md` 第 2 節
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-403

# 子代理遇 API 錯誤時保留部分輸出

依規格實作，一張 PR、兩個 commit，各自停下等 lead 審查。FR-403-04（背景執行）不做。lead 裁決：

- 第 6 點：CLI 的 forward 路徑不納入。
- 第 7 點：本單建立 `api_error/category.rs`，之後 SA-413 共用；介面只提供錯誤類型、HTTP 狀態、能否回部分輸出。
- 第 8 點：額度用盡的 429 也回部分輸出。
- 第 1～5 點由 pm 裁決，未回覆前照預設。
- 規格「實作時確認」三點：先讀程式查明，寫進 Reply；自動壓縮後取不到先前文字時，回報現況，不要自行擴大範圍。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `SA-427:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/SA-427.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME、假金鑰與本機 stub。錯誤訊息不得帶出憑證。

## Reply

### Lead 補充（2026-12-31）：與 SA-413 的分工

`api_error/category.rs` 只負責本單的分類。SA-413 的 `StopFailure` 對應表不同（例如串流中的 `error` 事件對應 `unknown`），之後另寫一個函式，不要為了共用而更改本單的分類結果。

### Lead 派工（2027-01-01）

**執行者：swe-20262796**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796`，分支 `SA-427-swe-20262796`，從目前的 main 開出。
- SA-415 也改了 `tool/agent.rs` 的 `build_exec_subagent`，尚未合入；本單避免重整那一段，之後合併時兩邊都保留。
- 錯誤與已產生的文字先以結構回傳，最後才組成字串：SA-420 的 PR 4 需要分開使用兩者。

### swe-20262796：Commit 1 `198fac7e3`（2027-01-01）

- 內容：`api_error/category.rs`（類型、狀態、能否回部分輸出）、`tool/agent/api_failure.rs`（`ApiFailure` 結構，訊息最後才組字串）、`tool/agent.rs` 接線、測試 `sa427_subagent_api_error.rs`、`d217_support/stub.rs` 加 `Reply::Failed`／`Reply::Drop`（未用 `d184_support`）。
- check（agent、cli `--tests`）通過；`MODULE-LINT OK 1662`。**測試尚未執行。**
- 實作時確認（讀碼）：
  1. `full_snapshot()` 在自動壓縮後仍含先前文字（壓縮另存狀態，不刪條目）。
  2. 上下文超限有 `RetryHints::context_overflow` 可辨識；本單對 400 一律分類 `unknown`、不回部分輸出。
  3. 實送模型取 `model_name()`（備援鏈全失敗時取最後嘗試的模型）再套 `modelOverrides`；備援成功切換後再以非備援錯誤失敗時，可能顯示切換前的模型。
- 與規格不同：串流 `rate_limit_error` 也歸 `rate_limit`、可回部分輸出（照 REQ「限流」）。
- 範圍限制：只涵蓋 `HttpStatusError`、`StreamApiError`、帶狀態碼的 `reqwest::Error`；自訂供應商（chat_completions）回的純文字錯誤照舊原樣回傳。

### Lead 審查 `198fac7e3`（Commit 1，2027-01-01）：通過，請接 Commit 2

- 結構先回傳、文字最後才組成，憑證遮蔽與原始 JSON 都有測試；串流 `rate_limit_error` 可回部分輸出，採用。
- **請在 Commit 2 補：**
  1. AC-403-02、03 要求 `is_error`，目前的測試沒有斷言。錯誤結果都加上 `"is_error":true`，成功帶部分輸出的加上不是 `is_error`。
  2. `a_dropped_connection_is_not_reported_as_an_api_error` 只斷言「沒有某段文字」，要同時斷言主代理確實收到錯誤結果，否則沒收到結果也會通過。
  3. 部分輸出是模型產生的內容，要走與一般子代理回報相同的長度上限與安全處理（FR-403-05），並測一個超過上限的案例。
- 備援切換後可能顯示切換前的模型：列為已知限制寫進筆記，不擴大範圍。
- D-390 也會改 `api_error.rs`，在不同函式，後合併的一方兩邊都保留。
- 測試請排在 SA-220 之後，篩選字 `sa427_` 與 `agent --lib`。

### Reply（swe-20262796，Commit 2：d4ac6a68a）

- check（agent、cli `--tests`）通過，MODULE-LINT OK 1662；**測試尚未執行**（含 Commit 1 的 `sa427_`）。
- 限流、過載、5xx 且已有文字：成功結果、`status: "partial"`；其他情形回錯誤。
- 補的三項：錯誤案例斷言 `is_error: true`、部分輸出斷言非 `is_error`；斷線案例同時斷言收到錯誤結果；超過上限案例 `oversized_partial_output_is_saved_instead_of_sent`。
- 上限：ommd 的一般子代理回報沒有明確上限，也沒有另外的安全處理可沿用（`result.to_string()`）。部分輸出超過 50,000 字元時比照工具結果存檔（REQ-294 的預設值），上限套在整份回報上。
- 備援模型顯示問題已列為筆記的已知限制。

### Lead 審查 `d4ac6a68a`（Commit 2，2027-01-01）：通過，放行

- 三項補強都已完成。50,000 字元上限比照工具結果存檔，採用。
- lead 核對：每次呼叫都建立新的子代理，歷史不含先前回合或父對話，所以 `full_snapshot()` 只有這次的內容。日後加入接續執行（REQ-148、SA-420 PR 4）時，要改成只取本次執行之後的條目；請把這句補進筆記，隨下一次 commit 即可，不必為此另外 commit。
- SA-220 的腳本結束後，以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa427/run.sh > /tmp/lead-fix2/427.out 2>&1`。執行期間不要動這個 worktree，有 FAIL 才回報。

### lead 稽核（2027-01-01）

未結。放行腳本 `sa427_` 失敗（log `/tmp/lead-pr3/sa427/test-oh-my-moda-cli_sa427_.log`），無 PR。下一步（lead）：讀失敗訊息後派修。

**Done：** 已派修 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-swe-20262998.md
