**Task ID:** D-067
**PR:** #517 https://github.com/wusung/oh-my-moda/pull/517
**分支：** D-067-swe-20262013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013
**Head：** 45ae5b097cea51e9f71b27a383ce8a765c52df11
**標題：** D-067: default／acceptEdits／plan 下工作目錄外讀取需核准（對標 CC）
**開立：** task_pr.py 2026-12-20 18:08:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-067
**分支：** D-067-swe-20262013
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013

## 本次修正（2026-12-20 swe-20262031，CI run 50606798680 FAIL job=scripts-e2e）
- 失敗仍是 `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`：main 既有缺陷（測試暫存 repo 沒複製 `task_ids.py`）。以 `git archive main scripts` 跑 CI 同一指令可重現。
- main 的 scripts-e2e 綠燈是「scripts 沒變動 → 略過」；本分支改了 `scripts/module-baseline.json`（D-067 的 `decide()` 下修基準），才觸發實跑而被擋。
- 修正 PR #518（`pr/swewt-test-taskids` `9059969fb`）仍 OPEN。前一輪只重推、不改程式，CI 原樣 FAIL。**Lead 範圍裁決（swe 代行，理由）**：一行改動、內容與 `9059969fb` 逐字相同，帶進本分支可解除阻塞，#518 之後合入不會衝突；不另做其他 scripts 修改。
- 已 `merge main`（無衝突），本分支才有 `scripts/py/task_ids.py`。
- build-test 失敗：本機 18 個與 main CI run 50609259881 的失敗清單逐條相同（d057 4、d060 5、sa104 1、sa133 5、sa202 2、sa202_interactive_tools 1），皆為 main 既有，本單未修。

```
45ae5b097 Merge branch 'main' into D-067-swe-20262013
d4b9597f9 D-067: test_bash_swe_wt 暫存 repo 補複製 task_ids.py（同 PR #518 9059969fb 內容；main 既有缺陷，本分支改 scripts/ 觸發 scripts-e2e 實跑而擋下）
1f105a24c D-067: 記錄 CI scripts-e2e 失敗根因（main 既有：test_swe_facts_multi_wt 未複製 task_ids.py，修正在 pr/swewt-test-taskids）
496a58ac1 D-067: default／acceptEdits／plan 下工作目錄外的讀取改為需核准
```

### 本輪本機驗證
- `cargo check --workspace --tests`：`Finished dev profile ... in 27.19s`
- `cargo test --workspace --no-fail-fast`：131 個 test binary，1716 passed／18 failed（清單＝main CI 既有 18 個）；`d067_read_outside_cwd` 2 passed。
- `python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'`：700 個測試，`test_bash_swe_wt` 通過；唯一失敗 `test_pr_lib.WorkerEnv.test_spawned_child_env_has_no_pane_vars` 是因為本機 herdr pane 環境變數，用 `env -i` 跑 OK（CI 不受影響）。
- `module_lint.py`：`MODULE-LINT OK 453`

## 驗收條件（沿用原 PR）
1. default（manual）／acceptEdits／plan 下 read／glob／grep 工作目錄（cwd＋additionalDirectories）外 → Prompt，訊息 `ommd requested permissions to read from {path}, but you haven't granted it yet.`；範圍內 Allow。
2. Auto／BypassPermissions Allow、DontAsk Deny 不變；deny 優先、allow 規則命中照放行。
3. symlink／`..`／glob base 跳出視為範圍外；`-p` 無 handler 照既有流程拒絕且原因原樣給模型。
4. `--add-dir` 旗標屬 SA-015（Pending），不在本單；tests/acceptance/ 依賴 cwd 外讀取的 4 支腳本由 lead 另交 qa。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
