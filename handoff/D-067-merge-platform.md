**Task ID:** D-067
**PR:** #517 https://github.com/wusung/oh-my-moda/pull/517
**分支：** D-067-swe-20262013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013
**Head：** 534a764526b0089ed510e3341ecc0c0bf26840b7
**標題：** D-067: default／acceptEdits／plan 下工作目錄外讀取需核准（對標 CC）
**開立：** task_pr.py 2026-12-21 00:35:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-067
**分支：** D-067-swe-20262013
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-swe-20262064.md（PR 檢查沒過，修正）

## 本次修正（2026-12-21 swe-20262064，修正 PR #517 CI FAIL 退回）

PR #517 曾退回：CI FAIL（run 50642203382／50646563432，d067_read_outside_cwd 兩支整合測試於 CI 載重下偶爾超時），且分支與 main 分歧（曾頭尾頭 45ae5b097／8a3761810 GitHub 無法合併）。本輪在原分支 D-067-swe-20262013 修正，只改本任務：

1. `git merge main`（不 rebase／force）：main 已前進至 2febb8ae2（PR #528 已合入），自動合併無衝突，commit 3ae58295f 納入主分支最新內容。
2. `docs/notes/swe/D-067.md`：補 `## 2026-12-21 swe-20262064` 節，記錄退回項目（引用 D-067-verify-fail.md 原文）、根因（CI 載重下 ommd 啟動／mock 伺服器 round-trip 偶爾超過原 20s 啟動 deadline / mock 10s 讀取超時，tool_result 未記錄 → bodies < 2；本機同 head 多輪 2/2 通過，實作邏輯無缺）、教訓；與修正同一個 commit（534a76452）。

## 本機驗證（worktree 內）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：全部通過，0 failed／0 panicked。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 478。
- CI scripts-e2e（test_swe_facts_multi_wt）與既有 `no model configured` 失敗屬 main 既有缺陷，非本任務檔案，未修；見 docs/notes/swe/D-067.md 歷史筆記。

## `git log --oneline main..HEAD`
534a76452 D-067: merge main 解與主分支分歧，補 PR #517 CI 退回筆記（swe-20262064）
3ae58295f Merge branch 'main' into D-067-swe-20262013
b826ae786 D-067: d067 整合測試於 CI 載重下偶爾超時，擴大截止與加入 round-trip 重試
d86db92f3 Merge origin/main into D-067-swe-20262013（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
f98c11d3b D-067: merge main（解 args.rs／args/help.rs 衝突：採 SA-043 host／none 新版 --permission-prompts 說明，保留 D-067 讀取範圍段落）
8a3761810 Merge branch 'main' into D-067-swe-20262013
9551a716a D-067: merge main（解 permission.rs classify_tool 衝突：保留 SA-203 is_plan_mode_tool 分支與 D-067 classify_read）
45ae5b097 Merge branch 'main' into D-067-swe-20262013
d4b9597f9 D-067: test_bash_swe_wt 暫存 repo 補複製 task_ids.py（同 PR #518 9059969fb 內容；main 既有缺陷，本分支改 scripts/ 觸發 scripts-e2e 實跑而擋下）
1f105a24c D-067: 記錄 CI scripts-e2e 失敗根因（main 既有：test_swe_facts_multi_wt 未複製 task_ids.py，修正在 pr/swewt-test-taskids）
496a58ac1 D-067: default／acceptEdits／plan 下工作目錄外的讀取改為需核准

## 驗收條件（沿用原 PR #517）
1. default／acceptEdits／plan 下 read／glob／grep 工作目錄（cwd＋additionalDirectories）外 → Prompt，訊息 `ommd requested permissions to read from {path}, but you haven't granted it yet.`；範圍內 Allow。
2. Auto／BypassPermissions Allow、DontAsk Deny 不變；deny 優先、allow 規則命中照放行。
3. symlink／`..`／glob base 跳出視為範圍外；`-p` 無 handler 照既有流程拒絕且原因原樣給模型。
4. `--add-dir` 屬 SA-015（Pending），不在本單；tests/acceptance/ 依賴 cwd 外讀取的 4 支腳本由 lead 另交 qa。

**--add-dir 說明：** 本單未加 `--add-dir` 旗標（屬 SA-015，Pending），ommd 目前亦無此旗標；範圍集合沿用 `block::working_directories`（cwd＋additionalDirectories）。SA-015 之後只要把旗標值併進該集合即生效，已於 PR 說明註明。

TASKPR OPEN 預期：更新同一張 PR #517，重新 review。
