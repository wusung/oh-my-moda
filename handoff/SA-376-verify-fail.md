**Task ID:** SA-376
**分類：** 實作缺陷
**來源：** lead 逐行審查 PR #1040 的 `54b1c548e`（2026-12-30）。前一位 swe 沒有等「可以開 PR」就開了 PR；PR 紀錄已寫「暫緩合併」，由 lead 解除。
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700（沿用同一分支與 PR，不另開）
**原派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-swe-20262700.md（缺陷清單在最後一節；第 3 個 commit 的內容在 C 節）

程式碼修正已由 lead 做成修正檔並通過編譯與 module_lint。以下 `Q=/home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py`。

1. 用 Bash 執行 `bash /tmp/lead-376/apply2.sh`，貼完整輸出（要有 `MODULE-LINT OK` 與新的 commit）。印出「停止」就停下回報。不要自己改這些檔。
2. 依序執行，前一個結束才跑下一個，記下 run 編號與 `test result` 行，項數都要大於 0：
   - `python3 -I $Q test oh-my-moda-model --lib`
   - `python3 -I $Q test oh-my-moda-cli sa376_`（22 項：代理 14、CA 8）
   - `python3 -I $Q test oh-my-moda-model sa261_`
   - `python3 -I $Q test oh-my-moda-cli d244_`
   - `python3 -I $Q test oh-my-moda-cli d245_`
   - `python3 -I $Q test oh-my-moda-cli d145_`
   - `python3 -I $Q test oh-my-moda-cli d116_`
   - `python3 -I $Q test oh-my-moda-cli d267_`（快速測試的執行環境若沒有 `socat`，相關項目會失敗；貼出訊息即可）
3. 有失敗：不要改斷言或產品碼，貼 `panicked at` 之後的內容，其餘照跑完，然後停下。
4. 全部通過 → 做原派工單 C 節（第 3 個 commit：`docs/usage.md` 與 `docs/notes/swe/SA-376.md`，兩者都在 worktree 根目錄的 `docs/`）。AC-327-10 的端到端測試若需要新增測試檔，先把做法寫在 Reply 再動手。只 commit，不重推。
5. 停下等 lead 審查。

**自動產生的交接單若要求重推（`task_pr.py open`）：本單優先，lead 寫「可以重推」之前不要執行。**

### lead 補充（2026-12-30）：PR #1040 的 CI 失敗原因

`build-test` 共 8 項失敗：`d116_subprocess_env` 5 項、`d267_plugin_*` 3 項（run 52722245139）。原因相同：`HTTPS_PROXY` 現在也用於 `http://` 端點（FR-327-07 P3，行為正確），這些測試設了假代理，送往本機端點的請求因此連不上。測試改設 `NO_PROXY=127.0.0.1`，已加進 `apply2.sh`（`/tmp/lead-376/fix3.patch`），產品不改。

## 重驗：PR #1040 review agent FAIL（head 54b1c548ebf2fcd17c13864edfdb56ecc111d592）
**來源：** 任務分支 `SA-376-swe-20262700` 的 PR #1040 review agent FAIL（head 54b1c548ebf2fcd17c13864edfdb56ecc111d592），PR https://github.com/wusung/oh-my-moda/pull/1040
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-376｜實作缺陷｜oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs `request_error`（新第 114 行）:`anyhow::Error::new(error).context(desc)` —— `anyhow::Error` 沒有 `.context` 方法（該方法來自 `anyhow::Context`，且僅對 `Result<T, E>` 實作），而該檔案 import 區（第 7～13 行）未匯入 `anyhow::Context`，diff 亦未補 → `cargo check -p oh-my-moda-model` 編譯失敗，未達成驗收條件「cargo check -p oh-my-moda-model 通過（無錯誤，僅 workspace 未使用 dependency 警告）」。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-376` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 更正（2026-12-30）：第 1、2 步由 triage 執行中

triage（因 PR #1040 的 CI 失敗）已執行 `apply2.sh`，commit 是 `30de32a02`，並在跑第 2 步的測試。因此：

- triage：把第 2 步剩下的測試跑完（含 `d116_`、`d267_`），結果寫在本檔最後。**不要重推、不要改程式**；PR 仍暫緩合併。
- 之後接手的 swe：HEAD 是 `30de32a02` 時，**跳過第 1 步**，第 2 步只補還沒有結果的項目，直接做第 4 步（`docs/usage.md` 與 `docs/notes/swe/SA-376.md`）後停下等審查。

### lead 更正（2026-12-30，取代上一節）：由 swe-20262705 接手

- **triage 停止處理本任務**：目前這項測試跑完就停，不要再啟動新的（同一分支同時跑會互相取消）。
- **swe-20262705**：HEAD 是 `30de32a02`，跳過第 1 步。已通過：model `--lib` 153、`sa376_` 22（52729054289）、model `sa261_` 8（52729613242）。等 triage 停下後，依序跑 `d244_`、`d245_`、`d145_`、`d116_`、`d267_`，再做第 4 步的文件，只 commit，停下等審查。
- review 說 `anyhow::Error` 沒有 `.context` 方法是**誤判**：這是 `anyhow::Error` 自己的方法，不需要匯入 `anyhow::Context`，而且 CI 已編譯成功。**不要為此改程式。**
- lead 寫「可以重推」之前不要執行 `task_pr.py open`。

### 測試結果（triage 已完成，2026-12-30；由 swe-20262705 接手後續）

triage 依 `apply2.sh`（commit `30de32a02`）已跑完以下項目，其餘由 swe-20262705 續跑：

| 測試 | 項數 | 結果 | run 編號 |
|------|------|------|----------|
| oh-my-moda-model `--lib` | 153 passed | QUICK PASS | 52728753126 |
| oh-my-moda-cli `sa376_` | 22 passed | QUICK PASS | 52729054289 |
| oh-my-moda-model `sa261_` | 8 passed | QUICK PASS | 52729613242 |
| oh-my-moda-cli `d244_` | 5 passed | QUICK PASS | 52729973284 |

未跑（留給 swe-20262705）：`d245_`、`d145_`、`d116_`、`d267_`。

**不重推、不改程式。** PR #1040 仍暫緩合併。

### lead 審查：第 3 個 commit 的文件不通過，套用修正後重推（2026-12-30）

程式與測試都通過（`30de32a02`）。`c7927c187` 的文件有錯：沒有寫出三項行為變更；把 `ALL_PROXY` 與其他變數的處理寫成相同（前者忽略後會直接連線，後者請求失敗）；筆記說 CA 整合測試還沒做，實際上 `sa376_ca.rs` 已在 `30de32a02`。另外，上次在 lead 放行前就更新了 PR，之後請等「可以開 PR」。

這次可以重推。用 Bash 執行 `bash /tmp/lead-376/open_pr.sh`，貼完整輸出；印出「停止」就停下回報。PR 紀錄中的暫緩合併行由 lead 刪除，你不要動。完成後停下。
