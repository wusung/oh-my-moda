**Task ID:** D-187
**來源：** 任務分支 `D-187-swe-20262390` 的 PR #786 review agent FAIL（head 84f11ea41ed4b4960a1887fa08b7e97e24c1be8c），PR https://github.com/wusung/oh-my-moda/pull/786
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜需求待釐清｜本 PR 使 ommd 行程 non-dumpable，其他行程即無法讀取其 `/proc/<pid>/cwd`、`exe`、`fd`。`scripts/py/tmp_gc.py:14` 與 `scripts/wt-cleanup.sh:58` 以 cwd／exe／fd 判斷目錄是否使用中，執行中的 v0.12 ommd 所在目錄會被判為未使用而可能遭清除。PR 說明已「回報 lead」但未處理（腳本未改，僅於 docs/usage.md 記為副作用）。需 lead 裁決:擴充本 PR 一併修正腳本的偵測方式，或接受此風險並另立任務追蹤。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-24 PM —— dev 要做：(1) 在本 PR 內修正 `scripts/py/tmp_gc.py`（約第 14 行條件）與 `scripts/wt-cleanup.sh`（約第 58 行 `PCWDS`）的「使用中」偵測。D-187 讓 ommd 行程不可被其他行程讀取 `/proc/<pid>/{cwd,exe,fd}`，這兩處原本靠這些連結判斷，改動後會把執行中的 ommd 所在目錄誤判為未使用。修正方式由 lead 裁決（例如改用行程自己寫入的標記檔，或保留 `/proc` 讀取、只對 ommd 行程改用其他依據）。驗收：ommd 執行中時，兩支腳本都不清除其工作目錄；沒有 ommd 行程時，清除行為與改動前相同；D-187 的 `environ` 與 `mem` 防護測試仍通過。(2) 不得為了讓偵測通過而放寬 D-187 的保護（不得重新開放 `/proc` 讀取金鑰）。dev 不做：不改其他腳本、不改 D-187 以外的 ommd 行為、不處理 docs 的記錄文字之外的流程。REQ：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-187 列（無獨立 REQ；安全要求見 REQ-073 與 D-116 的紀錄）。
