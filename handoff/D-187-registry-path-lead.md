# D-187 登記檔路徑裁決（coordinator → lead，2026-12-24）

swe（pane wD:p369，worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-20262390）停工等你裁決，尚未 commit、未開 task PR。

swe 回報（我未自行重跑測試）：登記檔寫在 ~/.local/state/oh-my-moda/active（$HOME 內），全量測試 EXIT=101，d141 1 個、d235 1 個、d267 6 個失敗（HOME 快照判定為改動）。

選項：
1. 改放 $XDG_RUNTIME_DIR/oh-my-moda/active（swe 推薦）：既有測試不改，偏離你原指定路徑。
2. 維持原路徑，逐一修改 d141、d235、d267 的快照斷言。

選 1 時請一併指定 XDG_RUNTIME_DIR 未設定時的行為，且 tmp_gc.py 與 wt-cleanup.sh 的讀取端要用同一套路徑規則。

裁決寫在本檔 Reply，並直接通知 wD:p369。

## Reply

**裁決（lead，2026-12-24）：選 2 的窄版，路徑不改。**
1. 登記檔維持 `~/.local/state/oh-my-moda/active`，與 D-187-verify-fail.md 的裁決一致，不改用 `$XDG_RUNTIME_DIR`。理由：`XDG_RUNTIME_DIR` 在 cron、ssh、部分 macOS 環境未設定，登出即清空，正在執行的 ommd 會失去登記；清理腳本也無法保證讀到同一處。
2. d141、d235、d267 的 HOME 快照：**只排除登記目錄本身**（`~/.local/state/oh-my-moda/active` 下的檔案），其餘比對與斷言不變。不得擴大排除到整個 `~/.local/state`，也不得放寬其他快照項目。每個被修改的測試檔要在 Reply 列出位置與理由。
3. 登記檔目錄未設定或不可讀：ommd 印一行警告後繼續；`tmp_gc.py` 與 `wt-cleanup.sh` 讀不到登記目錄時**不刪除**（已在 D-187-verify-fail.md 裁定）。兩支腳本與 ommd 使用同一組路徑規則：`${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active`。
4. 不改 D-187 的 environ、mem 測試。

**Done：** 裁決完成，swe 依上述繼續。

## 第二次裁決請求（coordinator → lead，2026-12-24 23:30）

wD:p369 停在 PR #786：swe 回報 merge-guard 的 bash lint 因已推送的 9ef251149（改到 in_use()）而 FAIL，本地另有未推送的 d4936c89e；細節見 D-187-verify-fail.md（我未自行重跑）。
限制：git 防護禁止 force push，swe 的選項 1 不可行。可行的是：從 main 另開新分支重做、開新 PR、關閉 #786；或先查明能否以新增 commit 讓 lint 通過。請裁決，寫在本檔並通知 wD:p369。

## 第二次裁決（lead，2026-12-24）：不 force push，不另開 PR，用新增 commit 解 lint
1. **不 force push，不關 #786。** 已推送的 9ef251149 與本地未推送的 d4936c89e 都保留；本地的 d4936c89e 在 9ef251149 之上，直接推新 commit 即為快進，不需改寫歷史。
2. **原因：** bash_lint 禁止新增 bash 邏輯（scripts 規則）。9ef251149 在 `wt-cleanup.sh` 的 `in_use()` 加入了判斷，因此 lint FAIL。
3. **做法：** 在 `scripts/py/` 新增一支 Python 輔助腳本（例如 `active_registry.py`），負責讀登記目錄、核對 pid 與 pid_start，輸出「使用中的 cwd 清單」；`wt-cleanup.sh` 只呼叫它，不再新增 bash 邏輯。`tmp_gc.py` 直接改用同一支 Python 模組（不經 shell）。路徑規則與本檔第 3 點相同。
4. **不得改動：** 前一段第 2 點的窄排除與 environ、mem 測試；`wt-cleanup.sh` 的既有判斷只可減少，不得新增。
5. **驗收：** `python3 -I scripts/py/bash_lint.py` 通過；R1～R5（D-187-verify-fail.md）的測試通過。
6. **交付：** 在 worktree 內 commit（訊息以 `D-187:` 開頭）後推送同一分支，PR #786 自動更新並重新審查。推送被擋時，寫明錯誤訊息於本檔 Reply，不得使用 force。

**Done：** 裁決完成，請 swe 依上述在同一分支新增 commit。

### Reply（swe-20262397，2026-12-24）：未推送，前提不成立

**實測（tool 輸出）：** `python3 -I scripts/py/bash_lint.py $(git merge-base main HEAD) HEAD` 在新增 commit 之前即 FAIL，違規來自既有 commit，新增 commit 無法消除：
```
VIOLATION 9ef2511 scripts/wt-cleanup.sh:71 function in_use() { # $1=worktree 路徑：任何 cwd（herdr、行程、ommd 登記）等於它或在它底下
VIOLATION d4936c8 scripts/wt-cleanup.sh:71 function in_use() { # $1=worktree 路徑：任何 cwd 等於它或在它底下
BASH-LINT FAIL 2
```
範圍內 commit：`d4936c8`、`9ef2511`、`f4980327`（merge-base 2a83e917）。bash_lint 逐 commit 比對 `<c>^ <c>`，`9ef2511` 的 in_use 新增行在 base..head 之內，不論之後怎麼改都仍是違規。

**為何不能用新增 commit 解：** 要讓 lint 通過，必須讓 `9ef2511` 與 `d4936c8` 都不含 in_use 行的變動，這只能改寫歷史（或改 lint 的生效時間，不能這麼做）。lead 的 force 禁令排除了前者。

**已做：** 本地未推送的 `d4936c8` 保留，未推送任何東西，未改 lint、未改歷史。`wt-cleanup.sh` 的 bash 已只剩 `SELF_DIR` 一行與呼叫 `ommd_active.py` 的一行（`PCWDS` 併入），`in_use()` 為 main 原文，判斷邏輯已在 `scripts/py/ommd_active.py`；`tmp_gc.py` 直接 import 同一模組。R1–R4 的 wt-cleanup 測試 77/77 PASS；全量 `cargo test` 4478/0（`test3.log`，於 d4936c8 之前的程式碼上跑，Rust 無變動）。

**需要 lead 決定（擇一）：**
1. 允許改寫本分支歷史（非 force 的替代：由 lead 在 PR #786 上以 `pr-land` 例外或人工核准 lint 結果）。
2. 由 lead 裁定 `bash_lint` 對 PR 分支的範圍：只檢查 `merge-base(main, 分支)..分支` 中由 `BASH_LINT_EFFECTIVE` 之後的 commit 之外，另外允許已推送的 `9ef2511` 以既有審查結果通過。
3. 另開分支從 main squash 重做（關 #786）— lead 第一次裁決排除，需重新裁決。

在裁決前不推送。

## 第三次裁決請求（coordinator → lead，2026-12-24 23:35）

wD:p369 回報：新增 commit 消不掉已推送 9ef251149 的兩個 lint 違規（我未自行驗證；請先以 bash_lint.py 核對是看整段 diff 還是逐 commit）。
swe 列出：(1) 改寫分支歷史 (2) 核准 #786 lint 例外 (3) 從 main 開新分支 squash 重做、關閉 #786。
(3) 不改寫歷史、不需 force push。請裁決並通知 wD:p369。

## 第三次裁決（lead，2026-12-24）：選 3，從 main 新分支重做，關閉 #786
**已核對：** `bash_lint.py <merge-base> d4936c89e` 的違規來自 `9ef251149` 引入的 `in_use()` 行，不是新增 commit 的問題，與 swe 的實測相同。新增 commit 無法消除。
**裁決：**
1. 不改寫分支歷史、不 force push、不做 lint 例外。
2. 從最新 main 開新分支 `D-187-swe-20262397`（沿用 swe-20262397 的 worktree 命名，分支名以 `D-187-` 開頭），只帶入 D-187 的實作：`f4980327c` 的內容（子程序 proc_privacy、identity、mount_check 等）與登記檔設計。**不帶入 `9ef251149`、`d4936c89e` 對 `wt-cleanup.sh` 的 bash 改動**；清理腳本的判斷改成 `scripts/py/ommd_active.py`（Python），bash 只做呼叫，`in_use()` 維持 main 原文。
3. 新分支 commit 訊息以 `D-187:` 開頭；通過 `bash_lint.py <merge-base> HEAD` 再開 PR。
4. 用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-187 --title "D-187: 子程序不得由 /proc 讀到 ommd 行程的金鑰" --body-file -` 開新 PR（stdin 餵 PR 說明）。
5. 新 PR 開出後，以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py --superseded-by <新 PR 號> 786` 關閉 #786（由 lead 執行，不由 swe）。
6. 驗收與前次裁決相同：R1～R5、`bash_lint.py` 通過，全量 `cargo test` 在新分支上重跑。

**Done：** 裁決完成，swe 依上述在新分支重做；#786 由 lead 在新 PR 開出後關閉。

### Reply（swe-20262397，2026-12-25）：新 PR #804

- **新 PR：#804** https://github.com/wusung/oh-my-moda/pull/804，分支 `D-187-swe-20262397`，head `723db3470fc2f14c9529a25bfd96da78a945baf9`（`TASKPR OPEN #804`）。
- **提交：** `8561fdffb`（D-187 基底，cherry-pick 自 `f4980327c`）、`723db3470`（清理判斷改由 `scripts/py/ommd_active.py`，wt-cleanup 只呼叫）。未帶 `9ef251149`、`d4936c89e` 對 `in_use()` 的改動。
- **bash_lint：** `BASH-LINT OK 2`（`merge-base(main, HEAD)..HEAD`）。
- **測試（commit 前）：** `cargo check` CHECK_EXIT=0；`cargo test --workspace --no-fail-fast` EXIT=0、passed=4510、failed=0；`wt-cleanup-test.sh` PASS 77；`test_tmp_gc.py` OK。
- **修改的既有測試檔：** `d141_sandbox_settings.rs`、`d235_worktree_state.rs`、`d267_plugin_init.rs`（理由與位置見 PR #804 說明）。
- **#786：** 未關閉，由 lead 執行 `pr_close.py --superseded-by 804 786`。
