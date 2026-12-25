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

## 重驗：PR #804 review agent FAIL（head 723db3470fc2f14c9529a25bfd96da78a945baf9）
**來源：** 任務分支 `D-187-swe-20262397` 的 PR #804 review agent FAIL（head 723db3470fc2f14c9529a25bfd96da78a945baf9），PR https://github.com/wusung/oh-my-moda/pull/804
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜需求待釐清｜清理腳本的使用中判斷範圍縮小，需裁定保護範圍。改動前 scripts/py/tmp_gc.py 以 /proc/<pid>/{cwd,exe,fd/*} 判斷 TMP 下 ommd-* 目錄是否使用中；本 PR 後 ommd 行程讀不到這些連結，tmp_gc.py 改只讀 ommd 登記（active_registry.rs 只寫 cwd）。因此 ommd 以 exe 或開啟檔案占用的 TMP 內 ommd-* 目錄不再受保護，閒置達 TMP_GC_AGE（預設 6 小時）即可被 --apply 刪除。PR 說明與 docs/usage.md 未把這點列為已知限制，docs/notes/swe/D-187.md 的教訓也要求列出所有 /proc 消費者並同 PR 處理。請 swe 補上 fd／exe 保護，或由 lead 明確裁定只保護 cwd 並把限制寫進文件。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-25 PM —— 保護範圍由 PM 裁定：(a) 保護 cwd 與 exe：ommd 登記檔（active_registry.rs，格式 `<pid_start>\t<cwd>`）加寫一列 exe 絕對路徑（ommd 自身 `/proc/self/exe` 的真實路徑）；ommd-sandbox 類 TMP 目錄若含登記的 exe 或 cwd，視為使用中，pid_start 不符或 pid 不存活則不計。tmp_gc.py 與 wt-cleanup.sh 的判斷同時讀這兩列。(b) fd（開啟檔案）不由登記覆蓋，不做保護：此為已知限制，必須寫入 docs/usage.md 與 docs/changelog.md（D-187 版本段），內容為「ommd 以開啟檔案占用的 TMP 內 ommd-* 目錄，若 cwd 與 exe 都不在其內，閒置達 TMP_GC_AGE（預設 6 小時）後可被 --apply 刪除」；已知限制不得以「已保護」表述。(c) 保護失敗關閉維持（沿用 lead 裁決 3 與 R4）。方法（登記格式、腳本實作）由 lead 確認，本 PM 裁定不改。dev 要做：(1) 上述 exe 登記列與 tmp_gc.py／wt-cleanup.sh 的讀取；(2) 補測試 R6：假登記檔含 exe 列且 pid 存活、pid_start 相符 → 該 TMP 目錄不刪；(3) usage.md 與 changelog 寫入 fd 已知限制；(4) 依 docs/notes/swe/D-187.md 教訓，在 PR 說明列出所有 /proc 消費者（tmp_gc.py、wt-cleanup.sh、identity.rs）與各自處置。dev 不做：不新增 fd 登記、不擴大保護範圍到其他 TMP 以外的目錄、不改 D-187 以外行為。REQ：無新增；安全要求見 REQ-073 與 D-116。

## 重驗：PR #804 review agent FAIL（head 7ebda6a2e8298b0f469fe78f5a395264f0020e5d）
**來源：** 任務分支 `D-187-swe-20262397` 的 PR #804 review agent FAIL（head 7ebda6a2e8298b0f469fe78f5a395264f0020e5d），PR https://github.com/wusung/oh-my-moda/pull/804
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜實作缺陷｜改動讓 ommd 的 /proc cwd／exe 不可讀，但 scripts/py/wt_target_gc.py（cwd 讀不到的略過，--apply 以 shutil.rmtree 刪 oh-my-moda/target）、scripts/py/sandbox_gc.py（--apply 以 shutil.rmtree 刪除）、scripts/py/wt_sweommd.py（--apply 對使用中判斷依 /proc cwd／exe，有改動者以 worktree remove --force 移除）仍以 /proc 判使用中且本 PR 未修改；PR 說明自列「未改，待 lead／coordinator」。與前一輪 FAIL 的根因（漏盤點 /proc 消費者）相同，執行中 ommd 所在目錄可被刪除。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #804 與 main 衝突（head d730edd8ceaf616b245e049c609b965353aa408d）
**來源：** 推進器（pr_pump.py scan）：分支 `D-187-swe-20262397` 的 PR #804 與 main 衝突（head d730edd8ceaf616b245e049c609b965353aa408d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #804 與 main 衝突（head 2628fc9c24a2415bc70ed6d495ba3c9a2560e2be）
**來源：** 推進器（pr_pump.py scan）：分支 `D-187-swe-20262397` 的 PR #804 與 main 衝突（head 2628fc9c24a2415bc70ed6d495ba3c9a2560e2be），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262397 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #804 review agent FAIL（head e1ea711e0ed461482374f0633d6cf4b46877579e）
**來源：** 任務分支 `D-187-swe-20262397` 的 PR #804 review agent FAIL（head e1ea711e0ed461482374f0633d6cf4b46877579e），PR https://github.com/wusung/oh-my-moda/pull/804
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜實作缺陷｜登記的 cwd 只在啟動時寫一次（oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs:338-341），之後 EnterWorktreeTool 以 set_current_dir 切換目錄（oh-my-moda/crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs:76）不更新登記。重現:以絕對路徑啟動 ommd（例 /home/ubuntu/.local/bin/ommd，cwd＝主 repo），以 path 參數經核准進入 /home/ubuntu/Workspace/oh-my-moda-wt/X；X 乾淨、分支已合入、閒置滿 6 小時且無其他 ACTIVE 條件，ommd 停在提示列。結果:/proc cwd 讀不到，登記仍是主 repo，proc_guard 的證據只有啟動時的絕對路徑（scripts/py/proc_guard.py:67-75，不涵蓋 X），wt-cleanup.sh 判 X 為 MERGED，--apply 移除執

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #804 CI FAIL（run 51681551767）（head ddb51dfbe714be96ecd0184ca29840f65471885b）
**來源：** 任務分支 `D-187-swe-20262397` 的 PR #804 CI FAIL（run 51681551767）（head ddb51dfbe714be96ecd0184ca29840f65471885b），PR https://github.com/wusung/oh-my-moda/pull/804
**失敗項目**：CI FAIL（run 51681551767）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa050_restricted::ac050_05_settings_env_does_not_enable_restricted run=51681551767 base=51665980493

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷


## 重驗：PR #834 review agent FAIL（head 29bedf64ae008a3b3c121da13cc614ee77bd6bba）
**來源：** 任務分支 `D-187-swe-20262441` 的 PR #834 review agent FAIL（head 29bedf64ae008a3b3c121da13cc614ee77bd6bba），PR https://github.com/wusung/oh-my-moda/pull/834
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜實作缺陷｜`-p` 模式收到 SIGTERM 時不再關閉 stdio MCP 伺服器（既有行為遺失）。`main` 先由 `enroll()` 安裝 SIGTERM 處理函式（oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs `remove_on_exit`），之後 `child_registry::install_signal` 只在處置仍為 `SIG_DFL` 時安裝（oh-my-moda/crates/oh-my-moda-mcp/src/child_registry.rs:178-181），因此略過 SIGTERM；`on_term` 交回 `SIG_DFL` 後直接結束，不執行 `atexit`，`shutdown_all` 不會被呼叫。重現:Linux 上 `ommd -p … --mcp-config` 掛一個 stdin EOF 後不退出的 stdio 伺服器（例:oh-my-moda-mcp 關閉測試的 linger 模式），工具清單取得後 `kill -TERM <ommd PID>`，結果伺

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷


## 重驗：PR #834 review agent FAIL（head 4dd141cb8f1d2f748ce1c489e99b9bdcd6a04efb）
**來源：** 任務分支 `D-187-swe-20262441` 的 PR #834 review agent FAIL（head 4dd141cb8f1d2f748ce1c489e99b9bdcd6a04efb），PR https://github.com/wusung/oh-my-moda/pull/834
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜需求待釐清｜本 PR 使 `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py` 對使用中 ommd 的保護失效，可刪除其工作目錄內容。這三支不讀新登記；`/proc/<pid>/cwd` 不可讀者被略過（`scripts/py/wt_target_gc.py:94-97`），只剩 `proc_guard` 證據，而本 PR 讓 `environ` 也不可讀（`scripts/py/proc_guard.py:104-108` 取不到 PWD／TMPDIR／HERDR_PANE_ID；檔頭第 4 行「environ 仍可讀」的前提不再成立）。重現:在 `ommd-sandbox/x`（或 `oh-my-moda-wt/X`）以絕對路徑啟動 ommd（例 `/home/ubuntu/.cargo/bin/ommd`，`ommd-moda` 即以此方式 exec），且沒有 herdr pane 或其他可讀行程的 cwd 在該目錄（例:`--background` 後 shell 已離開）。證據只剩執行檔路徑，非空但不涵蓋該目錄（`pr

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-26 PM —— dev 要做：(1) 在本 PR 內，`scripts/py/wt_target_gc.py`、`scripts/py/sandbox_gc.py`、`scripts/py/wt_sweommd.py` 的「使用中」判斷改讀 ommd 登記（沿用 2025-12-25 PM 裁定 (a) 的 cwd＋exe 列與 `pid_start` 規則，與 `tmp_gc.py`、`wt-cleanup.sh` 相同）；登記目錄讀不到或格式錯誤時，三支腳本都不刪除並印出原因。(2) `/proc` 讀不到 cwd 的行程不得略過而視為無保護，改為失敗關閉（與 2025-12-24 lead 裁決 3 一致）。(3) `scripts/py/park_wait.py`（以 `/proc` 掃描 worktree 內執行中程序）：先確認本 PR 之後是否失效；會失效則同樣納入本 PR；不會失效則在 PR 說明列出理由。(4) 依 `docs/notes/swe/D-187.md` 教訓，在 PR 說明列出全部 `/proc` 消費者（`tmp_gc.py`、`wt-cleanup.sh`、`wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`、`park_wait.py`、`identity.rs`、`proc_guard.py`）與各自處置。(5) 測試以假登記目錄與假 `/proc`（沿用各腳本既有注入點，如 `WT_TARGET_GC_PROC`、`WT_SWEOMMD_PROC`）；cases：登記存在且 cwd 讀不到 → 不刪；登記不可讀 → 不刪並印原因；不得執行真實刪除，目標限於測試目錄。(6) `fd` 已知限制維持 2025-12-25 裁定（`docs/usage.md`、`docs/changelog.md` 已要求記錄），不新增 fd 登記。**PM 覆寫：** 2026-12-24 lead 裁決將 `wt_target_gc.py`、`wt_sweommd.py` 交 coordinator（GC-ommd-proc-hidden）。本 PR 造成的保護回歸不得留在 main，故此二支與 `sandbox_gc.py` 改由本 PR 處理；coordinator 負責的其他項不變。dev 不做：不擴大保護到 TMP 與 worktree 以外的目錄；不改 D-187 以外的 ommd 行為；不新增 fd 登記。REQ：無新增；安全要求見 REQ-073 與 D-116。


## 重驗：PR #834 review agent FAIL（head 3652bedb614c4fa13a09e6abb2dd6c650355c3e6）
**來源：** 任務分支 `D-187-swe-20262441` 的 PR #834 review agent FAIL（head 3652bedb614c4fa13a09e6abb2dd6c650355c3e6），PR https://github.com/wusung/oh-my-moda/pull/834
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-187｜實作缺陷｜背景工作階段的 daemon 沒有登記。`main` 先執行 `enroll()`（oh-my-moda/crates/oh-my-moda-cli/src/main.rs:106、active_registry.rs 的 `enroll`／`remove_on_exit`），之後 oh-my-moda/crates/oh-my-moda-cli/src/commands/background/daemon.rs:75 以 `daemonize` 做兩次不經 `exec` 的 fork。daemonize 0.5.0 的兩個中間父行程都呼叫 `std::process::exit`（lib.rs:343、378），觸發 `atexit` 刪掉原 PID 的登記；存活的 daemon 是新 PID、沒有登記，並繼承 non-dumpable。重現:Linux 上以部署版（執行檔不在 `target/` 下）執行 `ommd --background -p <耗時提示>`，執行期間 `~/.local/state/oh-my-moda/active/<daemon P

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷


## 重驗：PR #834 與 main 衝突（head 5496480fe7b49bddf6699efc00f4bca77154295d）
**來源：** 推進器（pr_pump.py scan）：分支 `D-187-swe-20262441` 的 PR #834 與 main 衝突（head 5496480fe7b49bddf6699efc00f4bca77154295d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262441 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
