**Task ID:** D-114
**PR:** #693 https://github.com/wusung/oh-my-moda/pull/693
**分支：** D-114-swe-20262298
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262298
**Head：** 36301a0d089aeead4da4c6c562d63e2865ef730e
**標題：** D-114: 互動模式資料夾信任對話框（含 D-127 respawn --all）
**開立：** task_pr.py 2026-12-23 15:16:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
在還沒信任的資料夾啟動互動模式時，ommd 會先詢問；選 Yes 之前不執行專案的 hook、`statusLine`、git 設定中的程式或 MCP 伺服器，也不呼叫模型。實作 REQ-293（FR-293-01～12、14、16～18）與 D-127（FR-062-06）。

Task ID：D-114；分支 `D-114-swe-20262298`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262298`

## 本次修正（1da0311e5）

上次 review 指出，未信任資料夾執行 `/code-review` 時，`git diff` 會進入 submodule，執行 submodule 設定的程式。兩條路徑都已重現並修正。依 lead 裁決，這次把 ommd 執行的 git 命令與會啟動程式的設定列成矩陣逐格實測，另外找到兩個同類缺口，一併修正。

| 缺口 | 修正前（未信任） | 修正後 |
|---|---|---|
| `/code-review main...HEAD plus uncommitted changes`，submodule 設 `filter.x.clean` | 執行了 clean | 不執行 |
| `/code-review`，外層設 `diff.submodule=diff`、submodule 設 `diff.external` | 執行了 external | 不執行 |
| 矩陣發現：`git show <rev>:REVIEW.md` 指向 gitlink 時會顯示 commit，並以 repo 的 `gpg.program` 驗證簽章 | 執行了 gpg | 略過 `show` |
| 矩陣發現：`git worktree remove` 在目標 worktree 內執行 status，會讀到只屬於該 worktree 的 `filter.x.clean` | 執行了 clean | 略過 `worktree remove` |

做法都在 `repo_git.rs`，已信任時的參數不變：

- `diff`、`show` 在子命令之後插入 `--ignore-submodules=dirty --submodule=short`。submodule 指標變更仍在 diff 內；`submodule.<name>.ignore=none` 蓋不過這兩個參數。
- repo 設有 `gpg.*program` 時略過 `show`；啟用 `extensions.worktreeConfig` 時略過 `worktree remove`。其他命令不受這兩項影響。
- 清單以外的子命令，未信任時一律不執行。以後新增 git 呼叫時，要先確認並加入矩陣。

另依 lead 裁決，信任對話框改用顯示寬度計算列數，路徑含中文時不再低估。

### 呼叫點 × 設定

測試檔 `tests/d114_git_matrix.rs`，每格都接 PTY 實際執行。設定共 11 種：`filter.*` 的 clean、smudge、process，`diff.external`、`diff.*.textconv`、`diff.*.command`、`core.fsmonitor`、`core.hooksPath`、pager、`log.showSignature` 加 gpg、`format.pretty=%G?` 加 gpg。

下表列出不加防護時會執行程式的設定。**加上防護後，未信任時每一格都沒有執行程式。**

| git 命令 | 設定在外層 repo | 設定在 submodule |
|---|---|---|
| `diff <commit>` | clean、process、textconv、fsmonitor、pager | clean、process、external、textconv、command、fsmonitor、hooksPath |
| `diff <a> <b> -- <path>` | textconv、fsmonitor、pager | external、textconv、command |
| `diff --no-index` | clean、process、external、textconv、pager | 無 |
| `cat-file -e` | 無 | 無 |
| `show <rev>:<file>` | pager | 無 |
| `show <rev>:<gitlink>` | textconv、fsmonitor、pager、兩種 gpg | external、textconv、command |
| `apply` | clean、smudge、process | 無 |
| `status` | clean、process、fsmonitor、hooksPath、pager | clean、process、fsmonitor、hooksPath |
| `worktree add` | smudge、process、fsmonitor、hooksPath、pager | 無 |
| `worktree remove` | clean、process、fsmonitor、hooksPath、pager | 無 |

- 修正前仍會執行程式的格子：submodule 欄的 `diff` 與 `show <gitlink>`（fsmonitor、hooksPath 除外），以及外層欄 `show <gitlink>` 的兩種 gpg。
- 併入 D-152 後，矩陣再加入 `worktree add <base>`、`symbolic-ref`、`rev-parse <rev>^{commit}`、`rev-parse --absolute-git-dir`，未信任時同樣沒有執行程式。
- `gh pr diff <編號>`：實測它只執行 `git remote -v` 與 `git config --get-regexp`，測試以這兩個命令加 `git log -1` 代替。本機沒有 `glab`，`glab mr diff` **沒有實測**，只確認套用同一組環境變數。

## 併入 main

- #701（SA-341）：`settings.rs` 的衝突兩邊都保留，仍為 1286 行。
- #640（D-152）：採用新的 `base_ref.rs`，其中的 git 呼叫都經過 `repo_git`。`worktree.baseRef` 以 `-` 開頭時會拒絕，不會成為 git 的選項；已信任時也一樣。
- #703、#704：沒有衝突。
- main 新增的互動測試（d116、d124、d135、d184、sa089、sa314）加上 `OMMD_TRUST_WORKSPACE=1`。

## 行為變更

1. 既有資料夾第一次啟動互動模式會詢問一次。`--background`、`attach`、`respawn`、`--remote-control` 也先判定信任；沒有終端機時以結束碼 1 結束。
2. `-p`、CI 與子命令不詢問，但專案設定檔的 `permissions.allow` 要先信任才生效，被忽略時 stderr 印一行說明。`deny`、`ask` 照常。
3. 以管線餵輸入、沒有加 `-p` 的腳本，須加 `--trust-workspace` 或設 `OMMD_TRUST_WORKSPACE=1`。
4. `--worktree` 成功時不再顯示 git 自己的訊息（`Preparing worktree` 等），只顯示 ommd 的 `Created worktree`。
5. 未信任時，`/code-review … plus uncommitted changes` 不含 submodule 內尚未提交的修改。
6. `worktree.baseRef` 以 `-` 開頭時，`EnterWorktree` 回報錯誤。

其他：
- 未信任時，repo 設有 `filter` 等程式或 `includeIf` 會略過 `git status`，`--worktree` 以結束碼 1 結束。
- 新增 `ommd respawn --all`：只重啟執行中的工作階段，未信任的略過且繼續執行。
- safe mode 的專案 `allow` 改依信任判定。
- `-p` 的 `/stats`、`/usage d`、`/usage w` 在 endpoint 未受信任時也可使用。

## 審查重點

- git 防護：`oh-my-moda-agent/src/repo_git.rs` 的 `command_at`（本次修正）。
- `baseRef`：`oh-my-moda-agent/src/tool/enter_worktree_tool/base_ref.rs`。
- 判定只做一次：`oh-my-moda-cli/src/workspace_trust.rs` 的 `at_startup`，結果存在 `oh-my-moda-config/src/trust/session.rs`。
- 專案 `allow`：`settings/layer_merge/project_allow.rs`。
- 背景工作階段的信任紀錄：`commands/background/trust.rs`。

`.mcp.json` 核准規則（D-137）沒有改變：信任資料夾不等於核准其中的伺服器。

不經過 `repo_git` 的 git 呼叫有兩處，沒有修改：`git_install.rs`（使用者安裝外掛時的 `git clone`，沒有實測目前資料夾的設定是否影響它）與 `build.rs`（只在編譯時執行）。

## 驗收條件

REQ-293 FR-293-01～12、14、16～18 與 FR-062-06。本次修正對應 FR-293-11：未信任時，ommd 執行的 git 不得啟動 repo 設定的程式。

`oh-my-moda/tests/acceptance/` 沒有由本任務修改，驗收腳本的信任設定由 qa 另行處理。

## 測試

本機結果（105c9f438）：

- `cargo check --workspace --tests`：exit 0
- `cargo test`：3272 passed、0 failed、5 ignored。分成 `-p oh-my-moda-cli`（1531）與其他 crate（1741）兩路執行，合起來涵蓋整個 workspace
- `module_lint.py`：OK

修正前（1c867273b）執行新測試：`d114_submodule` 3 個全部失敗，`d114_git_matrix` 4 個中 3 個失敗；修正後全部通過。

## Commits

```
105c9f438 D-114: 併入 main（#703、#704），新測試加上信任設定，更新使用說明
f05092e37 D-114: 併入 main（#640），baseRef 走 git 防護並拒絕選項
ae6d09fe5 D-114: 併入 main（#701），解 settings.rs 衝突，新測試加上信任設定
1da0311e5 D-114: 未信任時 git 不進入 submodule，並補上 gpg 與 per-worktree 設定的檢查
1c867273b D-114: 未信任時不啟動 repo 設定的 pager，並拒絕條件式 include
922522365 D-114: 再併入 main，解 settings.rs 衝突，新測試加上信任設定
708572292 D-114: 併入 main，解 attach.rs 衝突，新測試加上信任設定
cf09dcb83 D-114: 既有測試加上信任設定與逾時，更新 usage 與教訓
272b5b149 D-114: attach、respawn、remote-control 判定信任，並加入 respawn --all（D-127）
251c9ee9f D-114: 互動模式資料夾信任對話框
f70e8ec8b D-114: 資料夾信任判定、專案 allow 與 git 加固（-p）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #693 ecc5a227dba826a6727542b43e0fa522407c9e5d（pr_merge.py）
