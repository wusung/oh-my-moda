**Task ID:** D-187
**來源：** 任務分支 `D-187-swe-20262390` 的 PR #786 review agent FAIL（head 84f11ea41ed4b4960a1887fa08b7e97e24c1be8c），PR https://github.com/wusung/oh-my-moda/pull/786
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜需求待釐清｜本 PR 使 ommd 行程 non-dumpable，其他行程即無法讀取其 `/proc/<pid>/cwd`、`exe`、`fd`。`scripts/py/tmp_gc.py:14` 與 `scripts/wt-cleanup.sh:58` 以 cwd／exe／fd 判斷目錄是否使用中，執行中的 v0.12 ommd 所在目錄會被判為未使用而可能遭清除。PR 說明已「回報 lead」但未處理（腳本未改，僅於 docs/usage.md 記為副作用）。需 lead 裁決:擴充本 PR 一併修正腳本的偵測方式，或接受此風險並另立任務追蹤。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-24 PM —— dev 要做：(1) 在本 PR 內修正 `scripts/py/tmp_gc.py`（約第 14 行條件）與 `scripts/wt-cleanup.sh`（約第 58 行 `PCWDS`）的「使用中」偵測。D-187 讓 ommd 行程不可被其他行程讀取 `/proc/<pid>/{cwd,exe,fd}`，這兩處原本靠這些連結判斷，改動後會把執行中的 ommd 所在目錄誤判為未使用。修正方式由 lead 裁決（例如改用行程自己寫入的標記檔，或保留 `/proc` 讀取、只對 ommd 行程改用其他依據）。驗收：ommd 執行中時，兩支腳本都不清除其工作目錄；沒有 ommd 行程時，清除行為與改動前相同；D-187 的 `environ` 與 `mem` 防護測試仍通過。(2) 不得為了讓偵測通過而放寬 D-187 的保護（不得重新開放 `/proc` 讀取金鑰）。dev 不做：不改其他腳本、不改 D-187 以外的 ommd 行為、不處理 docs 的記錄文字之外的流程。REQ：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-187 列（無獨立 REQ；安全要求見 REQ-073 與 D-116 的紀錄）。

## lead 裁決（2026-12-24）：修法（PM 已裁定在本 PR 內修，方法由 lead 定）
**不再讀 `/proc/<pid>/{cwd,exe,fd}`。** 改用 ommd 自己登記的工作目錄：
1. ommd 啟動時（`protect()` 之後）在 `~/.local/state/oh-my-moda/active/<pid>` 寫入一行：`cwd` 絕對路徑＋`pid_start`（`/proc/self/stat` 第 22 欄）。正常結束與 SIGTERM 時刪除。寫入失敗只印一行警告，不中止。
2. `scripts/py/tmp_gc.py` 與 `scripts/wt-cleanup.sh` 的「使用中」判斷：登記檔中 pid 仍存活（`/proc/<pid>/stat` 可讀）且 `pid_start` 相符的 cwd，視為使用中；其餘行程照舊用 `/proc/<pid>/cwd`（可讀時）。
3. **失敗關閉：** 登記目錄讀不到、或登記檔格式錯誤，兩支腳本都不刪除，並印出原因。
4. 例外（僅此處）：本單原派工單寫「不改 scripts/」，PM 2026-12-24 已明確要求修這兩支腳本，本 PR 允許改動，且只改這兩支。`wt_target_gc.py`、`park_wait.py`、`wt_sweommd.py` 不在本 PR，已依 GC-ommd-proc-hidden 交 coordinator。

## 驗收（以下要在本 PR 的測試中）
- R1：ommd 執行中，對應 worktree 的 `tmp_gc.py` 與 `wt-cleanup.sh` 都不刪除。
- R2：沒有 ommd 行程時，清除結果與改動前相同。
- R3：登記檔存在但 `pid_start` 不符（pid 被重用）→ 不視為使用中，照舊清除。
- R4：登記目錄不可讀 → 兩支腳本都不刪、印原因。
- R5：D-187 的 `environ`、`mem` 防護測試仍通過；既有斷言不改。
- 測試用假的登記目錄與假行程，不得讀真實行程環境，不執行真實刪除（以測試目錄內的檔案為目標）。

## 其他
- 審查提出的非阻擋項：`mount_check.rs:101` 寫 5.14，PR 說明寫 5.13，請統一；`node()` 對 `mount_by_statx` 的 ENOSYS 未退回 `mount_by_handle`，請修（4.11 以前的核心沙箱會全部拒絕執行）。
- 修正後重推 `D-187`，等新 head 的 review。

## 重驗：PR #786 merge-guard FAIL（head 9ef251149c70222fb1be511bc9c7225a37ae4e0b）
**來源：** 任務分支 `D-187-swe-20262390` 的 PR #786 merge-guard FAIL（head 9ef251149c70222fb1be511bc9c7225a37ae4e0b），PR https://github.com/wusung/oh-my-moda/pull/786
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 9ef2511 scripts/wt-cleanup.sh:71 function in_use() { # $1=worktree 路徑：任何 cwd（herdr、行程、ommd 登記）等於它或在它底下

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
