**Task ID:** D-114（PR #693 退回後的修正裁決）
**From:** lead
**To:** 接手 D-114 修正的 swe（啟動後由 lead 通知讀本檔）
**Background:** review 判定 FAIL，原文見 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-693-review.md 的 Reply。未信任資料夾的 `ommd -p --worktree <name>` 有兩條路徑會執行 repo 設定指定的程式，違反 FR-293-11。lead 讀碼（`crates/oh-my-moda-agent/src/repo_git.rs`）後認為成立；尚未實測重現。

**裁決（做法）：**
1. **Pager：** `restricted()` 加全域參數 `--no-pager`；`restrict_tool()` 給 `gh`、`glab` 的環境加 `GIT_PAGER=cat`。`setup_worktree` 執行 git 時不繼承 stdout（擷取輸出，失敗時仍印出 git 的錯誤訊息）。
2. **條件式 include：** 採 review 建議 2 的第一種做法，即 `PROGRAM_KEYS` 納入 `includeif.`，非 system／global 範圍出現任何 `includeIf.*` 就視為無法確認安全，不執行該命令。不採 `--no-checkout` 後重查，因為多一段中間狀態要清理。
3. `enter_worktree_tool.rs` 的 `worktree add` 必須走同一個檢查，不另寫一份。
4. 逐一確認所有以 `restricted()` 或 `command()` 執行的 git 都受這兩項保護；找到不經過 `repo_git` 的 git 呼叫時，列在 PR 說明。

**測試（先寫，修正前必須失敗）：** 每項都要有「已信任時會執行」的對照組，證明測試真的測得到。
- 在 pty 內設定 `pager.worktree=<程式>`；另測 `pager.worktree=true` 加 `core.pager=<程式>`。
- `includeIf "gitdir:**/worktrees/**"` 引入含 `filter.x.smudge` 的檔案；另測 `onbranch:`。
- `EnterWorktree` 工具的條件式 include 一例。
- 使用者全域設定含 `includeIf` 時，未信任資料夾的 git 照常執行（避免誤擋）。
- 若修正前無法重現其中一條，附實際輸出回報 lead，不要直接跳過。

**範圍：** 不改其他 D-114、D-127 行為。PR 說明附修正前後輸出。

## Reply

**Done：**（lead，2026-12-23）本單的裁決已由 swe 實作並推到 PR #693（head 1c867273b）。第三輪審查確認 pager 與條件式 include 兩項都已修正，並有對照測試。同一輪另外發現 `git diff` 會進入 submodule，改由 /home/ubuntu/Workspace/oh-my-moda/handoff/D-114-fix3-rulings-lead.md 追蹤，等 swe 空位派工。
