**Task ID:** DISK-full
**From:** 推進器（scripts/py/disk_gc.py，規則 16）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-31 18:26:03 `/home/ubuntu/Workspace/oh-my-moda-wt` 所在檔案系統用量 95.7% ≥ DISK_ALERT_PCT 95%（2026-12-18 根檔案系統滿 100%，git 無法建分支、推進器停擺）。
每 6 小時最多覆寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/DISK-full-coordinator.md`。
**磁碟：** total 1875G、used 1703G、avail 77G（95.7%）；清理前 95.7%
**本輪 wt-cleanup：** 觸發：磁碟 96% ≥ 85% → WT-CLEANUP DONE merged=0 stale=0 pruned=0 skipped=0 active=176 orphan=11 freed=0.0GB
**前 10 大 worktree target/：**
1. 5.6G `/home/ubuntu/Workspace/oh-my-moda-wt/D-206-swe-20262769/oh-my-moda/target`
2. 2.5G `/home/ubuntu/Workspace/oh-my-moda-wt/D-175-swe-ommd/oh-my-moda/target`
3. 2.3G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-20262762/oh-my-moda/target`
4. 2.1G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262770/oh-my-moda/target`
5. 1.6G `/home/ubuntu/Workspace/oh-my-moda-wt/D-061-swe-ommd/oh-my-moda/target`
6. 1.6G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-022-swe-20262772/oh-my-moda/target`
7. 1.5G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-394-swe-20262766/oh-my-moda/target`
8. 1.4G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262765/oh-my-moda/target`
9. 1.2G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262771/oh-my-moda/target`
10. 1.2G `/home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757/oh-my-moda/target`
**Scope:** 自動清理只做 wt_target_gc.py（閒置、無 pane／行程 cwd 的 target/）與 wt-cleanup.sh 的分類（MERGED 移除、STALE 刪 target/）；ACTIVE／KEEP 由 coordinator 判斷，不得未經審查刪原始碼、分支或未提交改動。
**Acceptance Criteria:** 用量 < 95%（`df -h /home/ubuntu/Workspace/oh-my-moda-wt`），處置與理由寫在 Reply 區。
**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/wt-cleanup.sh`（dry-run，唯讀）看 ACTIVE／KEEP 中佔空間的 worktree 與理由。
2. 依上表裁決：已無人做的任務交 lead 結案（之後 wt-cleanup 會判 MERGED／STALE）；仍有 pane／行程 cwd（ppid＝1、無 pane 的孤兒 ommd 不算）或閒置 < 門檻（TARGET_IDLE_H 2 小時；磁碟 ≥ DISK_ALERT_PCT 時 TARGET_ALERT_IDLE_H 0.75 小時）的大 target/ 與 lead 協調；其他大目錄（sccache、/tmp）自行判斷。
3. 處理後記錄 `df -h` 前後數字於 Reply。
**Notes:** 本單由推進器自動覆寫；推送由規則 15（work_audit.py）處理。

## Reply
