**Task ID:** SA-122
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium。
**前置：** D-383。

# `PreSkillShellCommand` hook

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-122 定案」一節（前面較早的 SA-122 節作廢）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-113-preskill-shell-command-hook.md`；實測在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/SA-122/`。

## 裁決

1. 規格的結果表全部採用。hook 只能擋下命令，**不能放行權限未核准的命令**；這一項與「權限拒絕時 hook 未觸發」都是必過測試。
2. 全部 hook 跑完才執行命令，避免前一個命令改掉 hook 腳本。
3. 格式錯誤的 hook 剔除並印警告；條文與規格不同時以 FR-113-05 為準。
4. 未測的來源（使用者層、managed、內建技能）照規格暫定做法，在筆記註明。

## 共同要求

- 依規格的三個 commit 做，每個 commit 後停下等 lead 審查。用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑；開工前核對行號。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-hooks -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit；訊息以 `SA-122:` 開頭，只加明確檔案。新支援的事件要更新 `d201_hook_events.rs`。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0，一律用隔離 HOME 與暫存目錄。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-122.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead。

## Reply

### lead（2027-01-02）

**前置解除：** D-383（PR #1136）已合入（`0f58c85dbc50`），可派，只缺 swe 名額。開工前重核行號。

**Done：** 已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20263013.md（commit 1）
