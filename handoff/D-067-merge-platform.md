**Task ID:** D-067
**PR:** #517 https://github.com/wusung/oh-my-moda/pull/517
**分支：** D-067-swe-20262013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013
**Head：** b826ae7867c209446a0e90a6749777e8897beed1
**標題：** D-067: default／acceptEdits／plan 下工作目錄外讀取需核准（對標 CC）
**開立：** task_pr.py 2026-12-20 23:52:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-067
**分支：** D-067-swe-20262013
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013

## 本次修正（2026-12-20 swe-20262059，修正 PR #517 CI FAIL run 50642203382）

CI 於相同 head 的相鄰 run 中，`d067_read_outside_cwd` 兩支整合測試一過一失（CI NEWFAIL 2 ... run=50642203382 base=50641420391），本機無法重複（連續 8 輪 2/2）。判定為 CI 載重下 ommd 啟動與本機 mock 伺服器 round-trip 偶爾超過原 20s 啟動 deadline 及 mock 10s 讀取超時，導致工具呼叫第二輪（tool_result）未記錄而斷言失敗（bodies < 2）。屬本任務自有測試的穩定性問題，僅修本任務：

- `oh-my-moda/crates/oh-my-moda-cli/tests/d067_read_outside_cwd.rs`：啟動 deadline 調為 60s、mock 讀取超時調為 60s，round-trip 不完整時重試最多 3 次；斷言語意不變（tool_result 須含 `requested permissions to read from {path}` 並命名該路徑；cwd 內讀取照常執行）。
- `docs/notes/swe/D-067.md`：補 `## 2026-12-20 swe-20262059` 筆記（結果、根因、教訓），與修正同一個 commit（b826ae786）。

## 本機驗證
- `cargo check --workspace --tests`：通過。
- `cargo test -p oh-my-moda-cli --test d067_read_outside_cwd`：連續 8 輪 2/2 通過。
- `permission::scope::read_tests`：10/10 通過；`module_lint` OK 469。
- 其餘全量失敗為主庫既有環境問題（無模型／憑證：auth、auth_status、sa074、sa201、loop_ Auto 分類器等），與本單無關，未修。

## `git log --oneline main..HEAD`
b826ae786 D-067: d067 整合測試於 CI 載重下偶爾超時，擴大截止與加入 round-trip 重試
d86db92f3 Merge origin/main into D-067-swe-20262013（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
f98c11d3b D-067: merge main（解 args.rs／args/help.rs 衝突：採 SA-043 host／none 新版 --permission-prompts 說明，保留 D-067 讀取範圍段落）
8a3761810 Merge branch 'main' into D-067-swe-20262013
9551a716a D-067: merge main（解 permission.rs classify_tool 衝突：保留 SA-203 is_plan_mode_tool 分支與 D-067 classify_read）
45ae5b097 Merge branch 'main' into D-067-swe-20262013
d4b9597f9 D-067: test_bash_swe_wt 暫存 repo 補複製 task_ids.py（同 PR #518 9059969fb 內容；main 既有缺陷，本分支改 scripts/ 觸發 scripts-e2e 實跑而擋下）
1f105a24c D-067: 記錄 CI scripts-e2e 失敗根因（main 既有：test_swe_facts_multi_wt 未複製 task_ids.py，修正在 pr/swewt-test-taskids）
496a58ac1 D-067: default／acceptEdits／plan 下工作目錄外的讀取改為需核准

## 驗收條件（沿用原 PR）
1. default／acceptEdits／plan 下 read／glob／grep 工作目錄（cwd＋additionalDirectories）外 → Prompt，訊息 `ommd requested permissions to read from {path}, but you haven't granted it yet.`；範圍內 Allow。
2. Auto／BypassPermissions Allow、DontAsk Deny 不變；deny 優先、allow 規則命中照放行。
3. symlink／`..`／glob base 跳出視為範圍外；`-p` 無 handler 照既有流程拒絕且原因原樣給模型。
4. `--add-dir` 屬 SA-015（Pending），不在本單；tests/acceptance/ 依賴 cwd 外讀取的 4 支腳本由 lead 另交 qa。
