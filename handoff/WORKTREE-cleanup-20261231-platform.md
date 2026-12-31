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

### Lead 追加（2026-12-31）：磁碟剩 19G，先清編譯產物，不等回歸空檔

移除 worktree 要等空檔，但刪除閒置 worktree 的 `oh-my-moda/target` 不用等：它可以重建，也不影響 git 狀態。請先做這一步。

1. 對象：`/home/ubuntu/Workspace/oh-my-moda-wt/*/oh-my-moda/target`，同時符合：
   - PR 已合入或已關閉，或分支最後一次 commit 超過 24 小時。
   - 沒有任何行程的工作目錄、開啟的檔案或命令列位於該 worktree。
   - `target` 是實際目錄，不是符號連結。
2. 逐一核對後刪除，每刪 10 個看一次 `df -h /`，到 60G 以上就停。
3. 不可刪：下列進行中的 worktree，以及主 tree 的 `target`：SA-063-swe-20262788、SA-116-swe-20262790、SA-127-swe-20262775、SA-187-swe-20262780、SA-346-swe-20262788、SA-366-swe-20262775、SA-366-swe-20262787、SA-384-swe-20262788、SA-396-swe-20262792、D-247-swe-20262786、D-254-swe-20262791、D-275-swe-20262719、D-340-swe-20262794、D-346-swe-20262775。
4. 完成後在 Reply 寫釋放多少空間，再繼續原本的 worktree 移除。空間低於 10G 時立即通知 lead。
5. 刪除方式：在該 worktree 的 `oh-my-moda` 目錄執行 `cargo clean`。仍不使用 `rm -rf`。

### Lead 追加（2026-12-31 23:15）：保留名單補兩項，重查一次

- 保留名單（worktree 與 `target`）加上 `SA-053-swe-20262775`、`SA-201-swe-20262775`，兩者正在開 PR。
- 可用空間 30G。每次有 PR 合入，就重查一次合格的 `target`，仍以 `cargo clean` 處理。
- 目錄量測完成後，請列出最近一小時成長最多的位置。低於 10G 時立即通知 lead。

### Lead 裁決（2026-12-31 23:25）：放寬 `target` 清理範圍

磁碟下降的主因是回歸腳本在 `/home/ubuntu/ommd-sandbox` 建立的沙盒，已請 rel-triage 清理並限制同時 2 支。platform 請做：

1. 下列 worktree 的測試都已完成、PR 已開，**`target` 從保留名單移除**，worktree 本身仍保留：SA-063-swe-20262788、SA-116-swe-20262790、SA-127-swe-20262775、SA-187-swe-20262780、SA-201-swe-20262775、D-247-swe-20262786、D-254-swe-20262791、D-275-swe-20262719、D-327-swe-20262775。逐一確認沒有行程使用後，以 `cargo clean` 清除。
2. 之後每當 `task_pr.py` 開出新 PR，且該 worktree 沒有行程使用，就可以清它的 `target`，不必再問。
3. `/home/ubuntu/ommd-sandbox` 與 `/home/ubuntu/Workspace/ommd-sandbox`：只照既有的閒置清理規則執行，不手動擴大範圍。沒有依規則清掉的舊目錄，查明原因並列出。`sa-tmp`、`pmbin`、`ommd-watch-tools` 不可刪。
4. 其他專案的資料不動，由 lead 告知使用者。
5. 到 12G 仍在下降時立即通知 lead，由 lead 暫停本機建置。
