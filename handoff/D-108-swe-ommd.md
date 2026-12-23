# D-108 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-108（defect，Low）：HTTP 529／`overloaded_error` 的退避支援兩個環境變數（REQ-168 FR-168-26；驗收 AC-168-32、AC-168-33）。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd`（分支 `D-108-swe-ommd`，從 main 9d1022382 開，已建好）。

## 需求
- `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`：預設 500，合法範圍 500～32000。
- `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`：預設 32000，合法範圍 32000～300000。
- 只套用到 HTTP 529 與串流中的 `overloaded_error`；其他錯誤（含 503、429）的退避不變。抖動、次數、`Retry-After` 規則不變。
- 值不是純數字或超出範圍：視為未設定（不截斷到邊界值），CLI 啟動時在 stderr 各印一行警告，含變數名、實際值、合法範圍；不影響執行與結束碼。空字串視為未設定，不警告。

## 背景（OMMD-WATCH 以 main 9d1022382 讀碼核對）
路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd/oh-my-moda/crates/` 之下。
- `oh-my-moda-model/src/retry/policy.rs`：`RetryPolicy { max_retries, base_delay }`、`from_env()`、`delay(attempt, retry_after_secs, jitter)`，封頂用常數 `MAX_DELAY`。
- `oh-my-moda-model/src/retry.rs:127`：`run` 中唯一呼叫 `self.policy.delay(...)` 的地方，此時 `error` 仍可借用。
- `oh-my-moda-model/src/retry/classify.rs`：已 import `HttpStatusError`（欄位 `status`）與 `StreamApiError`（方法 `is_overloaded()`）。
- `oh-my-moda-cli/src/retry_setup.rs`：`apply()`，啟動時驗證 `CLAUDE_CODE_MAX_RETRIES`。
- `oh-my-moda-model/tests/d048_stream_errors.rs:33` 與 `d049_long_generation_streaming.rs:30` 用完整欄位建立 `RetryPolicy`，加欄位後會編譯失敗，必須一起改。

## 修正範圍
1. `oh-my-moda-model/src/retry/policy.rs`：
   - `RetryPolicy` 加兩個公開欄位 `overloaded_base_delay: Option<Duration>`、`overloaded_max_delay: Option<Duration>`，`None` 表示沿用 `base_delay`／`MAX_DELAY`；`Default` 都給 `None`。用 `Option` 是為了讓 `base_delay` 設為 0 的既有測試在 529 時仍不等待。
   - 加兩個變數名常數，以及純函式 `parse_overloaded_delay(name: &str, raw: &str, min_ms: u64, max_ms: u64) -> Result<Option<Duration>, String>`：trim 後空字串回 `Ok(None)`；純數字且在範圍內回 `Ok(Some(..))`；其他（含超出 `u64` 的數字）回 `Err(訊息)`，訊息含變數名、實際值、範圍。
   - 加讀環境變數的函式，回傳兩個值與警告清單；`from_env()` 取用值、忽略警告（library 不直接印出）。另公開 `overloaded_delay_warnings() -> Vec<String>` 給 CLI 用。
   - `delay` 加一個 `overloaded: bool` 參數（放在最後）：`true` 時基準與封頂改用上述欄位，其餘計算不變。同步更新 `base_delay` 的註解。
2. `oh-my-moda-model/src/retry/classify.rs`：加 `pub(super) fn is_overloaded(err: &anyhow::Error) -> bool`：`HttpStatusError` 且 `status == 529`，或 `StreamApiError` 且 `is_overloaded()`。
3. `oh-my-moda-model/src/retry.rs`：`run` 傳入 `is_overloaded(&error)`；`pub use policy::{…}` 加上要公開的名稱。
4. `oh-my-moda-cli/src/retry_setup.rs`：`apply()` 在 max_retries 驗證之後，對每個警告 `eprintln!("warning: {msg}")`；更新函式註解。
5. 測試：
   - `d048_stream_errors.rs`、`d049_long_generation_streaming.rs` 兩處改為在最後加 `..RetryPolicy::default()`。
   - `oh-my-moda-model/src/retry/policy/tests.rs`：既有的 `p.delay(...)` 呼叫都補上 `false`；新增測試：
     - base 2000 ms、max 64000 ms、`overloaded = true`、jitter 0：第 1～7 次為 2、4、8、16、32、64、64 秒；同一個 policy 在 `overloaded = false` 時第 1～3 次為 0.5、1、2 秒。
     - `parse_overloaded_delay`：base 範圍下 `100`、`abc`、`0`、`-1` 都是 `Err`，max 範圍下 `400000` 是 `Err`，且訊息含變數名與實際值；邊界值 500、32000、300000 為 `Ok(Some(..))`；空字串為 `Ok(None)`。
   - `oh-my-moda-model/src/retry/classify/tests.rs`：新增一個測試，529 與 `overloaded_error` 為 true，503 與 `api_error` 為 false。沿用該檔既有的建構方式。
   - 測試不得用 `std::env::set_var`（會影響同程序的其他測試）。

## Steps
1. Read 上述每個要改的檔案（policy.rs、classify.rs、retry.rs 與兩個 tests.rs 讀全檔）。
2. 依修正範圍改檔。
3. commit 前逐項自查，每項寫出檔名與行號：
   - `rg -n '\.delay\(' oh-my-moda/crates/oh-my-moda-model` 的每個呼叫都有 4 個參數。
   - `rg -n 'RetryPolicy \{' oh-my-moda/crates -t rust` 的每個建立處都有給新欄位或 `..RetryPolicy::default()`／`..Self::default()`。
   - 每個用到的名稱都已 import；`mod policy` 是私有模組，CLI 用到的函式必須經 `retry.rs` 的 `pub use` 公開。
   - 沒有未使用的函式、常數或 import。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd commit -m "D-108: 529 退避支援環境變數（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd show --stat HEAD` 確認只有上述 8 個檔。
6. 用 Edit 把本檔最後一行 `REPLY-PENDING-D108` 換成：commit hash、lint 末行、Step 3 自查結果（含行號）、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend、不搬移既有檔案。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

### 完成狀態
全數完成，未停留步驟，未跑任何 cargo 指令（編譯檢查由 OMMD-WATCH 代跑），未 push／fetch／stash／amend。

- commit hash：`8bf6511013ba6f90c95904d7516c0ae0286b19b9`（branch `D-108-swe-ommd`）
- lint 末行：`MODULE-LINT OK 620`
- Step 3 自查結果（含行號）：
  - `rg -n '\\.delay\\('`：每個呼叫皆有 4 個參數。`src/retry.rs:127` `self.policy.delay(step.attempt, retry_after, self.timer.jitter(), is_overloaded(&error))`；`src/retry/policy/tests.rs:17,20,26,27,28,29,41,45,46,47` 均補上 `false`/`true`。
  - `rg -n 'RetryPolicy \\{'`：每個建立處皆有新欄位或 `..RetryPolicy::default()`。`src/retry/policy/tests.rs:34`、`src/retry/policy.rs:23`（struct 定義）、`src/retry/policy.rs:34`（Default）、`src/retry/policy.rs:40`（impl RetryPolicy）、`tests/d048_stream_errors.rs:33`、`tests/d049_long_generation_streaming.rs:30`；其餘 `d106_default_retry.rs:20`、`d106_fallback_retry.rs:67` 均已用 `..RetryPolicy::default()`。
  - 名稱皆已 import；`mod policy` 為私有模組，CLI 用到的 `overloaded_delay_warnings` 經 `src/retry.rs` 的 `pub use policy::{..., overloaded_delay_warnings, ...}` 公開。
  - 無未使用的函式、常數或 import（module_lint 通過）。
- 未完成的步驟與原因：無。

修改的 8 個檔（已 commit，commit 8bf651101，`git show --stat HEAD` 確認只有這 8 個）：
1. oh-my-moda/crates/oh-my-moda-cli/src/retry_setup.rs
2. oh-my-moda/crates/oh-my-moda-model/src/retry.rs
3. oh-my-moda/crates/oh-my-moda-model/src/retry/classify.rs
4. oh-my-moda/crates/oh-my-moda-model/src/retry/classify/tests.rs
5. oh-my-moda/crates/oh-my-moda-model/src/retry/policy.rs
6. oh-my-moda/crates/oh-my-moda-model/src/retry/policy/tests.rs
7. oh-my-moda/crates/oh-my-moda-model/tests/d048_stream_errors.rs
8. oh-my-moda/crates/oh-my-moda-model/tests/d049_long_generation_streaming.rs

試跑性質：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。

## 退回修正 1（OMMD-WATCH，2026-12-23）
審查 commit 8bf651101 發現下列問題。路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/retry/` 之下；只改這三個檔，另開一個 commit，不 amend。

1. **測試一定會失敗**：`policy/tests.rs:35` 的 `overloaded_delay_uses_own_base_and_cap` 把 `base_delay` 設為 `Duration::ZERO`，但第 45～47 行預期 `overloaded = false` 時得到 500、1000、2000 ms；實際會是 0。刪掉第 35 行的 `base_delay: Duration::ZERO,`，讓它採預設的 500 ms。
2. 同檔另加一個測試 `overloaded_falls_back_to_base_delay`：`RetryPolicy { base_delay: Duration::ZERO, ..RetryPolicy::default() }` 時，`delay(1, None, 0.0, true)` 等於 `Duration::ZERO`；`RetryPolicy::default()` 時，`delay(7, None, 0.0, true)` 等於 32 秒。
3. `classify.rs:61`：`.map_or(false, |e| e.is_overloaded())` 改為 `.is_some_and(|e| e.is_overloaded())`（clippy `unnecessary_map_or`）。
4. `policy.rs`：
   - `parse_overloaded_delay` 的錯誤訊息重複寫了三次，改成只組一次（例：先定義閉包 `let invalid = || format!(…);`，三處共用）。
   - `base_delay` 欄位的註解補上：529／`overloaded_error` 可由 `overloaded_base_delay` 另設。

步驟：改檔 → 對照 `delay` 的程式碼，逐一手算 `policy/tests.rs` 每個 `delay` 斷言的預期值 → 跑原 Step 4 的 lint，末行 OK 才 commit → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-108-swe-ommd commit -m "D-108: 修正退避測試與訊息重複（試跑）"` → 用 Edit 把下一行換成 commit hash、lint 末行、手算結果。一樣不跑 cargo。

### 完成狀態
全數完成，未停留步驟，未跑任何 cargo 指令（編譯檢查由 OMMD-WATCH 代跑），未 push／fetch／stash／amend。

- commit hash：`199dd2551d8a766522a4756b9b05cd2237eef8f6`（branch `D-108-swe-ommd`）
- lint 末行：`MODULE-LINT OK 620`
- 改動的 3 個檔（另開 commit，不 amend；不跨 retry 目錄外）：
  1. oh-my-moda/crates/oh-my-moda-model/src/retry/classify.rs
  2. oh-my-moda/crates/oh-my-moda-model/src/retry/policy.rs
  3. oh-my-moda/crates/oh-my-moda-model/src/retry/policy/tests.rs
- 各問題修正結果：
  1. 已刪除 `policy/tests.rs` 中 `overloaded_delay_uses_own_base_and_cap` 裡的 `base_delay: Duration::ZERO,`，改用預設 500 ms，讓 `overloaded = false` 第 1～3 次等於 500、1000、2000 ms。
  2. 已新增 `overloaded_falls_back_to_base_delay` 測試：`{ base_delay: Duration::ZERO, ..default() }` 時 `delay(1, None, 0.0, true) == Duration::ZERO`；`default()` 時 `delay(7, None, 0.0, true) == 32 秒`。
  3. `classify.rs`：`.map_or(false, |e| e.is_overloaded())` 已改為 `.is_some_and(|e| e.is_overloaded())`。
  4. `policy.rs`：`parse_overloaded_delay` 錯誤訊息改為用閉包 `let invalid = || format!(…);` 三處共用；`base_delay` 欄位註解已補上 529／`overloaded_error` 可由 `overloaded_base_delay` 另設。
- 手算驗證（對照 `delay` 程式碼，`JITTER_RATIO = 0.25`）：
  - `overloaded_delay_uses_own_base_and_cap`：overloaded=true，base=2000 ms，cap=64000 ms → attempt 1..=7 得 2000/4000/8000/16000/32000/64000/64000 ms；overloaded=false → 500/1000/2000 ms。全部與斷言相符。
  - `overloaded_falls_back_to_base_delay`：base_delay=0 且 overloaded=true → attempt 1 = Duration::ZERO；default() attempt 7 = 500 ms × 2⁶ = 32000 ms = 32 秒。
- 試跑性質：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
