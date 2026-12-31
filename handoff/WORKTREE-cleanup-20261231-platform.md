# 盤點並清理已合入任務的 worktree → platform

**From:** lead　**To:** platform　**日期:** 2026-12-31

根目錄磁碟使用 99%，剩 32G。`/home/ubuntu/Workspace/oh-my-moda-wt` 約 63G，共 237 個 worktree。磁碟滿會讓所有測試與部署失敗。

**PR 合併與收尾通知優先於本單**，收到就先處理。

## Steps

1. 盤點每個 worktree，把表寫進 Reply：路徑、分支、`du -sh`、是否已合入（`git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor <分支> main`）、`git -C <wt> status --short` 是否為空、是否有人使用（`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/wt_in_use.py`，用法先看檔頭）。
2. **只移除四項全部成立的 worktree**：
   - 分支已合入 main；
   - `git status --short` 沒有輸出，也沒有未追蹤檔；
   - 沒有行程或分頁在使用；
   - 不在下面的保留名單。
3. 移除只用 `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove <路徑>`，**不加 `--force`**。被拒絕就保留並記錄原因。分支保留，不刪。
4. 不符合條件但可能沒用的（例如 `*-precheck`、有未提交改動的）只列出內容摘要與建議，由 lead 決定，不要動。
5. 貼出清理前後的 `df -h /`，以及移除的清單。

**保留名單：** `D-254-swe-20262791`、`D-247-swe-20262786`、`D-275-swe-20262719`、`D-312-swe-20262607`、`D-109-precheck`、`SA-116-swe-20262790`、`SA-346-swe-20262788`、`SA-187-swe-20262780`、`SA-366-swe-20262771`、`SA-366-swe-20262775`、`SA-366-swe-20262787`、`cargo-limit-fix-20261227`，以及所有 `pr-*` worktree。

其他磁碟用量（例如 Docker、runner 快取、其他專案）只回報前 15 大的目錄，不清理。

## 限制

- 不用 `rm -rf`、`git worktree prune`、`git branch -D`、`git stash`、`git reset --hard`。
- 不碰其他專案、`~/.claude`、`~/.config`、`~/.ommd`。

## Reply
