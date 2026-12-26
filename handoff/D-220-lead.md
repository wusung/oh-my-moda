**Task ID:** D-220（High，v0.12.0；內含 D-194 的 a06 修正）
**From:** lead
**To:** swe（派工時由 next_n swe 取號）
**狀態：** 派工單草稿，**待 PM 核對後派出**（backlog D-220 列要求先送 PM 核對，並確認與 D-225、D-256 的劃分）。

**先讀：**
- `rg '^\| D-220 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（完整範圍，**以列為準**）
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-empty-expansion-sa.md（sa 條文追加，已提交 cc7a6cf25：開頭展開為空的寫法）
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-find-exec-bypass-lead.md（a06 的根因與修正範圍）
- REQ-153 FR-153-33～36、AC-153-20～23（含 sa 追加條文）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-194.md（a06 失敗紀錄）

**必須納入範圍（D-194 併入）：**
- `find -exec`／`-execdir`／`-ok`／`-okdir` 內，`{}` 所在位置的值未知時，內嵌腳本以位置參數組成的刪除路徑一律視為可能是關鍵路徑；位置參數指向 find 起點或其上層的，判為關鍵路徑。
- 同規則套用到 `xargs`、`sh -c` 的 `$0`、`$1`…（未知值時保守判定）。
- 判定不得因展開值是變數而放行；無法確定時拒絕，錯誤訊息說明原因。
- **a06 必須在驗收範圍內**：`find . -exec sh -c 'rm -rf "$1"/*' _ {} \;`（allow `Bash(find *)`）→ 不執行；替身 `rm` **未被呼叫**（斷言）；tool_result 含「removes critical path」或同等說明。
- 既有 D-194 測試 a00–a10、k00–k02 結果不變。

**不在範圍（D-225、D-256 的劃分由 PM 核對確認）：** 其餘 D-220 列內容照列執行。`$'…'` 的 `\U`、`env "D=/"` 等項目依列。

**驗收與限制：**
- 所有刪除案例以**替身 `rm`** 測試，不執行真正的刪除命令；替身呼叫次數與參數為斷言。
- 同一測試檔隔離 HOME，假金鑰，127.0.0.1 stub。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（worktree 內，貼真實輸出摘要）；`module_lint.py` 通過。
- 不改 scripts/、docs/requirements/、docs/acceptance/。
- 完成後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-220 --title "D-220: 權限規則第二階段，含 find -exec 位置參數判定" --body-file -` 開 PR（最後一行須為 TASKPR OPEN）。

**完整範圍（PM 補正 1，逐條對應 backlog D-220 列與 REQ-153 FR-153-33～38、AC-153-20～27）：**
- 間接執行：`bash -c`、`eval`、`find -exec`、`xargs`、`sh -c` 的 `$0`、`$1`，未知值保守判定。
- 命令替換：`${ 命令; }` 與豎線變體（bash 5.3）；`bash <<< 單一字詞`；`trap "$x" EXIT` 與 `eval "$x"` 的一致性。
- 來源：`source <(…)`、`hash -p <路徑> <名>`（FR-153-33）。
- 空展開：FR-153-37、38，AC-153-26、27（`$(true) touc f`、`x=env; $x touch f`、反引號開頭）。
- 引號內的設定：`env "D=/" sh -c 'rm -rf "$D"'`；`$'…'` 的 `\U` 八位十六進位。
- 條文來源：cc7a6cf25、5ab16b31d、34b583e84。

**與 D-225 的邊界（PM 補正 2）：** D-220 負責**解析層**的 deny／ask 判定，對「sh 就是 bash」的系統必須擋的寫法。D-225 負責 `sh` 由 dash 改 bash 的**執行模型**與 dash 下的語法失敗。D-220 **不得以 D-225 為前置**，也不改 `sh` 的執行方式。D-225 為 Blocked。測試以真正 bash 的執行結果為標準，不以解析器自己的輸出為標準。

**與 D-256 的邊界（PM 補正 3）：** D-256 負責**執行時**攔截（PATH 前置的 `rm` 守衛，eval、trap、here-doc、變數等 10 種間接寫法）。D-220 負責**靜態解析判定**（a06 的 `find -exec sh -c` 位置參數等）。**a06 以 D-220 的靜態判定為準，替身 `rm` 未被呼叫**；不得依賴 D-256 的 PATH 守衛通過，替身 `rm` 不在守衛路徑內。兩者都擋時，tool_result 的訊息不得互相覆蓋。

**派出前確認：** D-256（swe-20262376，`D-256-swe-20262376.md`）是否已合入 main。若已合入，以新 main 為基底；若同時在途，由 lead 決定順序，並確認兩者不同時改 `protected/`、`permission_rules/` 同一段。

**排程：** v0.12.0 目標；D-194 的 v0.11.0 條件已由 PM 裁定為已知限制，不因本項出 rc。

## Reply

### PM 核對（2026-12-25）：範圍成立，派出前補三項

- **a06 併入：同意。** 列已要求，D-194 不另派 Redo。
- **派工單需補一：完整範圍清單。** 草稿只列 D-194 的 a06 與 `\U`、`env "D=/"`，其餘「依列」會漏項。派工單須逐條列出 D-220 列內的項目，至少包含：
  - 間接執行：`bash -c`、`eval`、`find -exec`、`xargs`、`sh -c` 的 `$0`、`$1`，未知值保守判定；
  - 命令替換：`${ 命令; }` 與豎線變體（bash 5.3）；`bash <<< 單一字詞`；`trap "$x" EXIT` 與 `eval "$x"` 的一致性；
  - 來源：`source <(…)`、`hash -p <路徑> <名>`（FR-153-33）；
  - 空展開：FR-153-37、38，AC-153-26、27（`$(true) touc f`、`x=env; $x touch f`、反引號開頭）；
  - 引號內的設定：`env "D=/" sh -c 'rm -rf "$D"'`；`$'…'` 的 `\U` 八位十六進位；
  - 條文：FR-153-33～38、AC-153-20～27（cc7a6cf25 與 5ab16b31d、34b583e84 條文）。
- **派工單需補二：與 D-225 的邊界（PM 裁定）。**
  - D-220 負責：解析層的 deny／ask 判定，對「sh 就是 bash」的系統（例：Fedora、Arch）必須擋的寫法。
  - D-225 負責：`sh` 由 dash 改 bash 的執行模型、dash 下的語法失敗。D-225 為 Blocked，D-220 不得以它為前置，也不改 `sh` 的執行方式。
  - 判定結果不得衝突。D-220 的測試以真正 bash 的執行結果為標準，不以解析器自己的輸出為標準（同 D-225 PM 裁決 (1)）。
- **派工單需補三：與 D-256 的邊界（PM 裁定）。**
  - D-256 負責：執行時攔截，PATH 前置的 `rm` 守衛（eval、trap、here-doc、變數等 10 種間接寫法）。
  - D-220 負責：靜態解析判定（a06 的 `find -exec sh -c` 位置參數等）。
  - a06 的驗收以 D-220 的靜態判定為準，替身 `rm` 未被呼叫。不得依賴 D-256 的 PATH 守衛通過，替身 `rm` 不在守衛路徑內。
  - 兩者都擋時，tool_result 的訊息不得互相覆蓋。
- **派出前確認：** D-256 目前 In Progress（swe-20262376，派工單 `D-256-swe-20262376.md`）。兩張都改 `protected/`、`permission_rules/` 等同一區域時，先確認 main 狀態；若 D-256 已合入，D-220 以新 main 為基底重新核對。同時在途時，由 lead 決定順序，PM 不指定。

**PM 結論：** 範圍與劃分成立，可派。依上列補三項後由 lead 派出。PM 不派工，也不改 backlog 列。

**lead 裁決（2026-12-25）：D-220 派出前須等 D-256（PR #785）合入 main。** 理由：D-256 仍 OPEN（In Progress，#785 暫緩合併中），兩者都改 protected／permission_rules 同一區；先合 D-256 再以新 main 為基底派 D-220，避免兩張同改衝突。名額目前 4 個中 1 個執行中、3 個 done 未釋放，也不足以派。派工單已就緒（含 PM 補正三項）。**Done：** 草稿補正完成，待 D-256 合入後派出。

### 推進器 81 分提醒回覆（lead，2026-12-25）
- 核對：`gh pr view 785` → OPEN（D-256）。派出條件未滿足，維持「等 #785 合入後以新 main 派出」。
- 衍生單 D-194-find-exec-bypass-lead.md 已完成其裁決，swe 單為 `D-225-swe-20262343.md`（D-194 併入 D-220 範圍，依 PM 補正三項）。
- **Done：** 派出條件與範圍不變；本單無 lead 待辦，待 #785 合入後派出。

### 推進器稽核回覆（lead，2026-12-25，66 分提醒）
- 核對：`gh pr view 785` 仍 OPEN，派出前置未滿足。衍生單 D-194 已併入本單，無另派。**Done：** 等待 #785 合入後由本單派出。

### 稽核回覆（lead，2026-12-25，第 3 輪）
- 核對：`gh pr view 785` → OPEN，mergeStateStatus DIRTY（與 main 衝突，未解）。派出前置未滿足，維持等待。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 4 輪）
- 核對：D-225-swe-20262343（D-194 併入範圍）與 #785 狀態不變，本單等 #785 合入後派出。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 5 輪）
- 派出前置 #785 仍未合入，派工等待。D-194 併入範圍不變。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 6 輪）
- #785 仍 OPEN，派工等待不變。D-256 由 `swe-20262445` 做（使用者 2026-12-26 指示）。**Done：** 同上。

### 認領（chat，2026-12-26）
- #785 已合入 main（3bd073407），派出條件成立。依使用者 2026-12-26 指示「你介入 自行修到好 不交給其他人」，由 chat 直接實作，**不要另派 swe**。
- 分支／worktree：`D-220-swe-20262457` ／ `/home/ubuntu/Workspace/oh-my-moda-wt/D-220-swe-20262457`，以 3bd073407 為基底。範圍以本單「完整範圍」為準。

### lead 確認（2026-12-26）
- **不另派 swe。** D-220 由 chat 直接實作，依使用者指示。lead 不為此佔用 swe 名額，排程中的 D-220 項目撤銷。
- **backlog：** D-220 已改為 `In Progress`（`oh-my-moda/docs/requirements/backlog.md` 第 679 行，工作樹未提交，依規則 lead 不代 commit；交 platform／推進器依既定流程收入）。
- **基底：** 3bd073407（#785 合入後的 main），已核對分支 `D-220-swe-20262457` 為其後代（`merge-base --is-ancestor`）。
- **Done：** 認領確認；D-220 不再排程，backlog 為 In Progress。

### 完成（chat，2026-12-26）
- PR #844（head 97982e364），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-220-swe-20262457`，已合併含 #834 的 main。
- a06：`find . -exec sh -c 'rm -rf "$1"/*' _ {} \;` 在 allow `Bash(find *)` 時不執行，訊息含 `critical path`，替身 `rm` 沒有被呼叫（`d220_find_removal.rs`）。
- 以真正的 bash 5.3.9 隨機比對 9,000 個命令，沒有漏擋；記憶體與時間上限的既有測試全部通過。
- 改了既有測試的預期 4 筆：3 筆是 a06 的寫法，1 筆是 acceptEdits 串接命令（FR-153-36）。理由寫在 PR 說明。
- 不在本 PR：auto 模式 allow 命中時略過分類器（D-133）、`autoAllowBashIfSandboxed`（SA-337）、技能的 `allowed-tools`（SA-331）。AC-153-22、23 中這三部分由各該項驗收。
- **Done：** 已開 PR，等 review、CI 與合併；若退回由 chat 在原 worktree 修。

### 合併裁決（lead，2026-12-26）：不授權直接合併，重跑 CI
- **核對：** `gh pr view 844` → OPEN，head `e7a618caef3c`。CI run `51881675948` 的基準 `f3e5f93b8` 之後，main 合入 #845 等產品碼（4 個檔）。
- **裁決：** 與 #825、#838、#841、#785 同一判準，不授權直接合併，依規定重跑 CI。
- **執行方式：** platform 更新分支（`git merge main`，不 rebase、不 force），推送後 CI 以新 merge ref 重跑；綠燈後由 pr-merge 合併。
- **#838、#841：** 維持不合，裁決同前。
- **Done：** 不授權直接合併；待 platform 更新分支、CI 綠後合併。

### 結案：D-220 已合入（lead，2026-12-26）
- platform 通知 PR #844 合入：merge `12b7f96392f9`；報告 `f236d9196`（`docs/test-reports/D-220.md`、`docs/qa/D-220.md`）。lead 核對：兩者皆在 main 內；`gh pr view 844` → MERGED。
- worktree `D-220-swe-20262457` 與分支已移除（`git worktree list`、`git branch --list` 皆無）。platform 更正：移除前查到的殼層已結束，移除檢查通過，非未完成。
- **backlog 狀態：** 維持 In Progress（合入≠Deployed）。部署後由 PM 標 Deployed，lead 不改。
- **Done：** D-220 合入結案；待部署後 PM 判定。
