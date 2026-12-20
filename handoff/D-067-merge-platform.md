**Task ID:** D-067
**PR:** #517 https://github.com/wusung/oh-my-moda/pull/517
**分支：** D-067-swe-20262013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013
**Head：** f98c11d3bf69e19714fc495aa66b8a5ddea72bf4
**標題：** D-067: default／acceptEdits／plan 下工作目錄外讀取需核准（對標 CC）
**開立：** task_pr.py 2026-12-20 22:56:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-067
**分支：** D-067-swe-20262013
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013

## 本次修正（2026-12-20 swe-20262054，與 main 衝突）
- `git merge main`（main `98e4d5856`，不 rebase）。衝突：`oh-my-moda-cli/src/args.rs`（permission_prompts doc comment）、`args/help.rs`（PERMISSIONS 段）。main 的 SA-043（`65188fddc`）把 `--permission-prompts` 改為 CC 值 host／none 並整段重寫；衝突區塊採 main 新版，D-067 獨立段落（help.rs「Reads outside the working directories」、PLAN MODE 補述、setup.rs 警告）保留。
- `git diff main...HEAD --stat`：10 files changed, 488 insertions(+), 23 deletions(-)；與目前 main `4b5a2b863` 試合併（merge-tree）無衝突。

```
f98c11d3b D-067: merge main（解 args.rs／args/help.rs 衝突：採 SA-043 host／none 新版 --permission-prompts 說明，保留 D-067 讀取範圍段落）
8a3761810 Merge branch 'main' into D-067-swe-20262013
9551a716a D-067: merge main（解 permission.rs classify_tool 衝突：保留 SA-203 is_plan_mode_tool 分支與 D-067 classify_read）
45ae5b097 Merge branch 'main' into D-067-swe-20262013
d4b9597f9 D-067: test_bash_swe_wt 暫存 repo 補複製 task_ids.py（同 PR #518 9059969fb 內容；main 既有缺陷，本分支改 scripts/ 觸發 scripts-e2e 實跑而擋下）
1f105a24c D-067: 記錄 CI scripts-e2e 失敗根因（main 既有：test_swe_facts_multi_wt 未複製 task_ids.py，修正在 pr/swewt-test-taskids）
496a58ac1 D-067: default／acceptEdits／plan 下工作目錄外的讀取改為需核准
```

### 本輪本機驗證
- `cargo check --workspace --tests`：`Finished dev profile ... in 33.03s`
- `cargo test --workspace --no-fail-fast`：136 個 test result，3 個 FAILED binary：
  - d060_max_tokens（cli 3＋model 2）：main 既有失敗，PR #514 修，本單未修。
  - d018_input_echo `d018_backspace_edits_line`（PTY 時序，負載下不穩）：單獨重跑 `test result: ok. 4 passed; 0 failed`。
- `d067_read_outside_cwd`：`test result: ok. 2 passed; 0 failed`

## 驗收條件（沿用原 PR）
1. default（manual）／acceptEdits／plan 下 read／glob／grep 工作目錄（cwd＋additionalDirectories）外 → Prompt，訊息 `ommd requested permissions to read from {path}, but you haven't granted it yet.`；範圍內 Allow。
2. Auto／BypassPermissions Allow、DontAsk Deny 不變；deny 優先、allow 規則命中照放行。
3. symlink／`..`／glob base 跳出視為範圍外；`-p` 無 handler 照既有流程拒絕且原因原樣給模型。
4. `--add-dir` 旗標屬 SA-015（Pending），不在本單；tests/acceptance/ 依賴 cwd 外讀取的 4 支腳本由 lead 另交 qa。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
