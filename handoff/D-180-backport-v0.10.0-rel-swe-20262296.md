**Task ID:** D-180-backport-v0.10.0
**標題：** D-180 回移 v0.10.0：核准提示不得被終端控制字元偽裝（擋 v0.10.0 正式版）
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262296
**Assignee:** rel-swe-20262296
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-180-backport-v0.10.0
**分支：** D-180-backport-v0.10.0（已登記，基底 v0.10.0-rc.5 `372db8914`）
**優先度：** 高（擋 v0.10.0 正式版，做成 v0.10.0-rc.6）

**Background：** 接手 rel-swe-20262294。該分頁在 08:52 被推進器關閉，因為原單的 Task ID 寫成 `D-180`，被對到 main 的 PR #675。產品碼還沒有改動，worktree 只有一個未追蹤的測試檔 `oh-my-moda/crates/oh-my-moda-cli/tests/d180_prompt_spoof.rs`，保留續用，但先與 main 版比對。

**規格：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262294.md 的「先讀」「Scope」「Acceptance Criteria」「Steps」「Notes」全部適用，以下列為準的除外：
1. main 的修正已合入（PR #675，合併 commit `1a685fdce91f`）。原單的 `git diff main...1a4474d5b` 現在會是空的，改用 `git -C /home/ubuntu/Workspace/oh-my-moda diff 1a685fdce91f^1 1a685fdce91f`。
2. Steps 1 的 `status --short` 應該只有上述一個未追蹤檔。
3. Reply 寫在本單，不寫在原單。
4. 完成後執行：`herdr agent prompt wD:p2F0 "D-180 回移 v0.10.0 已備妥：/home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262296.md"`，停下等待。

**重申：**
- 不開 PR、不合併 main、不寫合併單、不執行 `backport-register.sh` 或 release.sh。推進器若催你開 PR，以本行為準。封存由 rel-triage 執行。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
