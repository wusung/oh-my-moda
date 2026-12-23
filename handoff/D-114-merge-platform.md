**Task ID:** D-114
**PR:** #693 https://github.com/wusung/oh-my-moda/pull/693
**分支：** D-114-swe-20262298
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262298
**Head：** 1c867273bba2923de029b17bb5d4bfc35b045a15
**標題：** D-114: 互動模式資料夾信任對話框（含 D-127 respawn --all）
**開立：** task_pr.py 2026-12-23 12:40:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
在還沒信任的資料夾啟動互動模式時，ommd 會先詢問；選 Yes 之前不執行專案的 hook、`statusLine`、git 設定中的程式或 MCP 伺服器，也不呼叫模型。實作 REQ-293（FR-293-01～12、14、16～18）與 D-127（FR-062-06）。

Task ID：D-114；分支 `D-114-swe-20262298`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262298`

## 本次修正（1c867273b）

上次 review 指出，未信任資料夾的 `ommd -p --worktree <name>` 仍會執行 repo 設定指定的程式。兩條路徑都已重現並修正：

- **Pager**：git 接到終端機時會啟動 `pager.worktree` 或 `core.pager`。未信任時改加 `--no-pager`，`gh`、`glab` 則設 `GIT_PAGER=cat`；`--worktree` 執行 git 時改為擷取輸出，失敗時把 git 的錯誤訊息附在 ommd 的錯誤後面。
- **條件式 include**：`includeIf` 的條件可能到新 worktree 內才成立，事先檢查看不到。未信任時，repo 設定只要有任何 `includeIf`，就不執行會讀寫工作區內容的 git，`--worktree` 以結束碼 1 結束。使用者全域設定的 `includeIf` 不受影響。

`EnterWorktreeTool` 與 `--worktree` 共用 `repo_git::command` 的檢查，沒有另寫一份。

`tests/d114_git_config.rs` 修正前後的結果：

| 測試 | 修正前 | 修正後 |
|---|---|---|
| `pager.worktree=<程式>`（PTY） | 執行了 pager | 通過 |
| `pager.worktree=true` 加 `core.pager`（PTY） | 執行了 pager | 通過 |
| `includeIf "gitdir:**/worktrees/**"` | 執行了 smudge | 通過 |
| `includeIf "onbranch:one"` | 執行了 smudge | 通過 |
| `EnterWorktreeTool` 加 `includeIf` | 執行了 smudge | 通過 |
| 全域 `includeIf` 照常執行 | 通過 | 通過 |
| 建立失敗時顯示 git 錯誤 | 通過 | 通過 |

條件式 include 的測試以「已信任時會執行 smudge」為對照組。Pager 的對照組是在 PTY 內直接執行 `git worktree add`：ommd 擷取輸出後，已信任時也不會啟動 pager，無法用 ommd 自己當對照。

不經過 `repo_git` 的 git 呼叫有兩處，本次沒有修改：

- `commands/plugin/install/git_install.rs`：使用者安裝外掛時的 `git clone`，輸出已擷取。沒有實測目前資料夾的 git 設定是否影響它。
- `oh-my-moda-cli/build.rs`：只在編譯時執行。

## 行為變更

1. 既有資料夾第一次啟動互動模式會詢問一次。`--background`、`attach`、`respawn`、`--remote-control` 也先判定信任；沒有終端機時以結束碼 1 結束。
2. `-p`、CI 與子命令不詢問，但專案設定檔的 `permissions.allow` 要先信任才生效，被忽略時 stderr 印一行說明。`deny`、`ask` 照常。
3. 以管線餵輸入、沒有加 `-p` 的腳本，須加 `--trust-workspace` 或設 `OMMD_TRUST_WORKSPACE=1`。
4. `--worktree` 成功時不再顯示 git 自己的訊息（`Preparing worktree` 等），只顯示 ommd 的 `Created worktree`。

其他：
- 未信任時，ommd 執行的 git 不會啟動 repo 設定的程式（pager、`core.fsmonitor`、hooks、`filter.*` 等）；repo 設有 `filter` 等程式或 `includeIf` 時略過 `git status`。
- 新增 `ommd respawn --all`：只重啟執行中的工作階段，未信任的略過且繼續執行。
- safe mode 的專案 `allow` 改依信任判定。
- `-p` 的 `/stats`、`/usage d`、`/usage w` 在 endpoint 未受信任時也可使用。

## 審查重點

- git：`oh-my-moda-agent/src/repo_git.rs`、`oh-my-moda-cli/src/setup.rs` 的 `setup_worktree`（本次修正）。
- 判定只做一次：`oh-my-moda-cli/src/workspace_trust.rs` 的 `at_startup`，結果存在 `oh-my-moda-config/src/trust/session.rs`。
- 專案 `allow`：`settings/layer_merge/project_allow.rs`。
- 背景工作階段的信任紀錄：`commands/background/trust.rs`。

`.mcp.json` 核准規則（D-137）沒有改變：信任資料夾不等於核准其中的伺服器。

## 驗收條件

REQ-293 FR-293-01～12、14、16～18 與 FR-062-06。本次修正對應 FR-293-11：未信任時，ommd 執行的 git 不得啟動 repo 設定的程式。

## 測試

本機結果（1c867273b）：

- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：2970 passed、0 failed、4 ignored
- `module_lint.py`：OK

新測試在 `tests/d114_*.rs`。約 40 個既有測試檔加上 `OMMD_TRUST_WORKSPACE=1`，會啟動伺服器或背景行程的測試加上逾時與清理。

d180 `path_prompts_are_safe` 與 sa210_fixed_bar `sigterm_restores_terminal` 在前一輪高負載時各失敗 1 次，根因未證實；本次完整測試都通過。

`oh-my-moda/tests/acceptance/` 沒有修改，驗收腳本的信任設定由 qa 另行處理。

## 另外發現（不在本次範圍）

沒有設定 `worktree.baseRef` 時，測試中的 `EnterWorktreeTool` 以 `name` 建立 worktree 會失敗（`fatal: invalid reference:`）。`WorktreeSettings` 的 `Default` 給的是空字串，不是文件所寫的 `fresh`。本次測試明確設定 `baseRef` 避開。

## Commits

```
1c867273b D-114: 未信任時不啟動 repo 設定的 pager，並拒絕條件式 include
922522365 D-114: 再併入 main，解 settings.rs 衝突，新測試加上信任設定
708572292 D-114: 併入 main，解 attach.rs 衝突，新測試加上信任設定
cf09dcb83 D-114: 既有測試加上信任設定與逾時，更新 usage 與教訓
272b5b149 D-114: attach、respawn、remote-control 判定信任，並加入 respawn --all（D-127）
251c9ee9f D-114: 互動模式資料夾信任對話框
f70e8ec8b D-114: 資料夾信任判定、專案 allow 與 git 加固（-p）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
