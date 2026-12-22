**Task ID:** DISK-full
**From:** 推進器（scripts/py/disk_gc.py，規則 16）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-22 22:23:02 `/home/ubuntu/Workspace/oh-my-moda-wt` 所在檔案系統用量 99.9% ≥ DISK_ALERT_PCT 95%（2026-12-18 根檔案系統滿 100%，git 無法建分支、推進器停擺）。
每 6 小時最多覆寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/DISK-full-coordinator.md`。
**磁碟：** total 1875G、used 1777G、avail 2G（99.9%）；清理前 98.7%
**本輪 wt-cleanup：** 觸發：刪除 1 條遠端分支、磁碟 99% ≥ 85% → WT-CLEANUP DONE merged=0 stale=0 pruned=0 skipped=0 active=75 orphan=12 freed=0.0GB
**前 10 大 worktree target/：**
1. 54.9G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200/oh-my-moda/target`
2. 25.6G `/home/ubuntu/Workspace/oh-my-moda-wt/D-115-swe-20262207/oh-my-moda/target`
3. 25.3G `/home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210/oh-my-moda/target`
4. 24.3G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262211/oh-my-moda/target`
5. 17.9G `/home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100/oh-my-moda/target`
6. 17.3G `/home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037/oh-my-moda/target`
7. 14.3G `/home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218/oh-my-moda/target`
8. 13.5G `/home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209/oh-my-moda/target`
9. 13.5G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20262216/oh-my-moda/target`
10. 13.4G `/home/ubuntu/Workspace/oh-my-moda-wt/D-130-swe-20262226/oh-my-moda/target`
**Scope:** 自動清理只做 wt_target_gc.py（閒置、無 pane／行程 cwd 的 target/）與 wt-cleanup.sh 的分類（MERGED 移除、STALE 刪 target/）；ACTIVE／KEEP 由 coordinator 判斷，不得未經審查刪原始碼、分支或未提交改動。
**Acceptance Criteria:** 用量 < 95%（`df -h /home/ubuntu/Workspace/oh-my-moda-wt`），處置與理由寫在 Reply 區。
**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/wt-cleanup.sh`（dry-run，唯讀）看 ACTIVE／KEEP 中佔空間的 worktree 與理由。
2. 依上表裁決：已無人做的任務交 lead 結案（之後 wt-cleanup 會判 MERGED／STALE）；仍有 pane／行程 cwd 或閒置 < TARGET_IDLE_H（2 小時）的大 target/ 與 lead 協調；其他大目錄（sccache、/tmp）自行判斷。
3. 處理後記錄 `df -h` 前後數字於 Reply。
**Notes:** 本單由推進器自動覆寫；推送由規則 15（work_audit.py）處理。

## Reply
