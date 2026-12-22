**Task ID:** RELEASE-v0.10.0-rc.3（卡出版：只擋 v0.10.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.10.0-rc.3（待正式線；基底 v0.10.0-rc.2，切點 main ed81199，分支 release/v0.10.0）失敗：CI FAIL（GitHub Actions run 51127286762，https://github.com/wusung/oh-my-moda/actions/runs/51127286762）：cargo test 失敗：d137_mcp_project_approval::interactive_yes_is_stored_per_directory_in_user_state d137_mcp_project_approval::sources_outside_the_project_can_approve。主執行檔未變動（0.10.0-rc.2）。本線任務：D-065 D-070 D-079 D-083 D-084 D-085 D-088 D-092 D-094 D-095 D-096 D-100 D-105 SA-130 SA-210；cherry-pick：D-079 D-137 SA-064；revert：D-105。
**CI：** GitHub Actions run 51127286762（https://github.com/wusung/oh-my-moda/actions/runs/51127286762）：CI FAIL 51127286762 tests=2 d137_mcp_project_approval::interactive_yes_is_stored_per_directory_in_user_state,d137_mcp_project_approval::sources_outside_the_project_can_approve；CI 失敗清單：cargo test 失敗：d137_mcp_project_approval::interactive_yes_is_stored_per_directory_in_user_state d137_mcp_project_approval::sources_outside_the_project_can_approve（工具輸出見下方 Evidence）
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.10.0`（從 v0.10.0-rc.2 建分支 <TaskID>-backport-v0.10.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.10.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.10.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.10.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.10.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.10.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.10.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.10.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.10.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/layout.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/layout/tests.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/legacy.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/progress.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/term.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/tests.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/interactive/bar_input.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/statusline/default_line.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/turn_interrupt/race_tests.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/tests/sa210_fixed_bar.rs
> [release/v0.10.0 4ba1b3dc5] Merge pull request #620 from wusung/SA-064-swe-20262227
>  Author: Wusung Peng <twkoci@gmail.com>
>  Date: Wed Dec 23 01:11:34 2026 +0800
>  5 files changed, 586 insertions(+), 132 deletions(-)
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/login/secret_input.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/login/secret_input/tests.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/tests/sa064_login_cancel.rs
> [release/v0.10.0 8787792c2] Merge pull request #621 from wusung/D-079-swe-20262228
>  Author: Wusung Peng <twkoci@gmail.com>
>  Date: Wed Dec 23 01:45:33 2026 +0800
>  19 files changed, 755 insertions(+), 421 deletions(-)
>  create mode 100644 docs/notes/swe/D-079.md
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/add_from_claude_desktop/tests.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/config/entry_edit.rs
>  rename oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/config/{project_file.rs => entry_format.rs} (55%)
>  delete mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/config/local_store/tests.rs
>  create mode 100644 oh-my-moda/crates/oh-my-moda-cli/tests/d079_mcp_preserve_entries.rs
> PUSH OK 分支 release/v0.10.0
> RUN 51127286762 commit=8787792c2f7600cc06b10652cf17d8a666b0ef08 branch=release/v0.10.0
> JOB changes success
> JOB scripts-e2e in_progress
> JOB build-test failure
> JOB windows-build success
> JOB fmt success
> JOB lint success
> JOB deps success
> JOB release-bin skipped
> FAILED d137_mcp_project_approval::interactive_yes_is_stored_per_directory_in_user_state
> FAILED d137_mcp_project_approval::sources_outside_the_project_can_approve
> CI FAIL 51127286762 tests=2 d137_mcp_project_approval::interactive_yes_is_stored_per_directory_in_user_state,d137_mcp_project_approval::sources_outside_the_project_can_approve
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

### rel-triage（2026-12-23 01:56）

**這次是新原因：D-137 的測試前提不適用 v0.10.0，不是產品缺陷。** SA-210 的衝突已解除，6 項挑回與 1 項 revert 都成功。CI 2049 項中只有 2 項失敗，各重試 3 次都失敗，不是偶發。

- **根因（讀碼與 CI 輸出，尚未在本機重現）：**
  - `d137_mcp_project_approval` 把 managed 設定指向不存在的檔案，ommd 因此 fail-closed，拒絕工具呼叫。這個行為 main 與 v0.10.0 相同。
  - main 有 SA-305，啟動時就先開 MCP 伺服器，所以測試通過。v0.10.0 排除了 SA-305，伺服器等工具呼叫才啟動，因此「應載入」的斷言失敗。
  - v0.9.0 的 backport `11a6f6c78` 已用一行測試修正處理同一問題。先前只確認 v0.10.0 挑回無衝突，漏查這項差異。
- **裁決：不排除 D-137（安全修正），做 backport。** 已登記 `56b0235d5740-backport-v0.10.0`：內容為 #629 加一行測試設定，不改產品碼。
- **派工：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.10.0-rel-swe-20262245.md
- **main 也補同一行（PM 裁決）：** 工具全被拒絕時，「不得執行」的斷言沒有意義。另開 PR，分支 `RELEASE-v0.10.0-d137-test`，不擋 rc.3。
- **PM 裁決：** D-137、D-079 都擋 v0.10.0 正式版，不排除、不略過。PM 的成因分析與上述一致。
- **02:08 更新：** rel-swe 已在本機重現那 2 項失敗，加上測試設定後 5 項全過，根因證實。backport 已核對並封存（4d4558731），`--plan-picks 0.10.0` 為 `picks=6 reverts=1`，無 REJECT，等 release.sh 重出 rc.3。
- **影響：** v0.10.0-rc.2 與主執行檔不變。封存前若又有 v0.10.0 修正合入 main，本單可能再被重寫一次。

（release.sh 2026-12-23 02:26:27：v0.10.0-rc.3 出版 PASS，本單結案歸檔）
