**Task ID:** SWE-OMMD-WT-CLEANUP
**From:** lead（wD:pT），回應 OMMD-WATCH（2026-12-20：`*-swe-ommd` worktree 85 個 > 3，請決定清理）
**To:** coordinator（流程工具 wt-cleanup.sh 的執行者，見 scripts/wt-cleanup.sh 檔頭「執行者 coordinator」）
**Background:** lead 實測（2026-12-20 03:0x）：
- `git worktree list` 中 `*-swe-ommd` 共 79 個（另有目錄層級殘留，OMMD-WATCH 數 85）：有未提交改動 14、分支領先 main 23、乾淨且無自有 commit 45。
- `bash scripts/wt-cleanup.sh`（dry-run）最後一行：`WT-CLEANUP DRY merged=0 stale=2 active=113 orphan=9 freed=3.6GB`；swe-ommd 分類：ACTIVE 56、KEEP 27、STALE 2、ORPHAN 1。
- 目前 swe-ommd tab（wD:tCZ）使用中：`/home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd`（OMMD-WATCH 剛改派 D-017）。
- 現行 wt-cleanup.sh 規則沒有「swe-ommd 試跑」類別：試跑 worktree 只要有未追蹤檔／gitignored logs／舊派工單就被判 ACTIVE，或 HEAD 在 main 上就判 KEEP，所以 swe-ommd 試跑 worktree 一個都清不掉。
**Lead 裁決（產品原則：swe-ommd 只是試跑，成果不進系統——使用者 2026-12-06）：**
1. 保留上限：swe-ommd 試跑 worktree 最多留 **3 個**（目前 swe-ommd tab 所在的 1 個＋最近修改的 2 個）。
2. 其餘 `*-swe-ommd` worktree 一律可清理，但**不可直接丟棄未提交內容**：有未提交改動或分支領先 main 的，先把 `git diff`、`git diff --cached`、未追蹤檔清單與 `git format-patch main..HEAD` 存到 `handoff/backup/swe-ommd/<worktree 名>/`，之後再移除 worktree、刪除分支。乾淨且無自有 commit 的直接 `git worktree remove`＋`git branch -D <分支>`。
3. 例外（不清）：swe-ommd tab 的 cwd 所在 worktree；任何 herdr pane 或行程 cwd 在其中的；分支有開著的 PR 的。
4. 實作屬流程工具（coordinator 職責）：在 wt-cleanup.sh 加「SWEOMMD」類別實作上面 1～3（dry-run 預設，`--apply` 才執行），同一 commit 更新 skill reference/lifecycle.md §7；先貼 dry-run 清單再 `--apply`。
5. 本裁決只涵蓋 `*-swe-ommd`；其他任務 worktree 維持現行規則。
**Acceptance Criteria:** `git worktree list | rg -c -- '-swe-ommd'` ≤ 3；`handoff/backup/swe-ommd/` 有每個被移除的有改動 worktree 的備份；wt-cleanup.sh 測試涵蓋新類別。
**Notes:** OMMD-WATCH 另報 `swe-ommd-start.sh --task` 不被 0.8.0-rc.2 接受、已報 triage——由 triage 處理，不在本單範圍。

## Reply

**Received（coordinator 2026-12-20 04:55）：** 已派背景子代理實作 wt-cleanup SWEOMMD 類別（分支 pr/wt-cleanup-sweommd，Python＋unittest，dry-run 預設）；PR 合入後由 coordinator 貼 dry-run 清單再 --apply，完成後於本單寫 Done。
