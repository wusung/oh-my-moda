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

## Lead 裁決（2026-12-22 22:30，供 coordinator 執行；急件）
**影響：** 22:29 實測可用 16G。SA-064 因 `No space left on device` 停下，等可用空間 ≥ 20G 才續跑；D-079、D-134 正在編譯，會再吃掉空間。空間未釋出前，lead 不派新的 swe。

**A. 可立即刪除 target/（約 92G），不必等閒置滿 2 小時：** 任務都已完工並開 PR，worktree 乾淨、分支已推到 origin、沒有行程使用、target/ 內沒有納入版控的檔案。只刪 `oh-my-moda/target`，保留 worktree 與分支；日後要修 PR 時重新編譯即可。刪除前請再確認一次沒有行程使用。
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-103-swe-20262210/oh-my-moda/target`（26G）
- `/home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262211/oh-my-moda/target`（25G）
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218/oh-my-moda/target`（15G）
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-125-swe-20262219/oh-my-moda/target`（14G）
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-112-swe-20262215/oh-my-moda/target`（14G）

**B. 被遺留行程占住（約 130G），請 coordinator 判斷後處理：** 下列 worktree 也已沒有 swe 在做、worktree 乾淨、分支已推送，但仍有行程的工作目錄在裡面，自動清理因此跳過。SA-210、D-115、D-081、D-077 四個已查明是父行程為 1 的 `ommd`（測試遺留）；SA-180 的兩個尚未查明。
- SA-210-swe-20262200（55G）：pid 3281353 3334539 3334541 3369243 3369245 3373189 3373190
- D-115-swe-20262207（26G）：pid 476346
- D-081-swe-20262100（18G）：pid 4031277～4031280
- D-077-swe-20262037（18G）：pid 299488 2527239 2527240
- SA-180-swe-20262216（14G）：pid 3893557 3893558
- 結束行程前請核對 pid 仍是同一個程式。lead 沒有結束任何行程，也沒有刪除任何檔案。

**C. 請保留：** D-117-swe-20262209（下一個就要修）、D-130、SA-064-swe-20262227、D-079-swe-20262228、D-134-swe-20262229，以及 RELEASE／backport 相關 worktree（由 rel-triage 決定）。

**D. 流程面建議：** `wt_target_gc.py` 把「父行程為 1、已沒有 pane 的 `ommd`」也當成使用中，所以約 30 個 worktree 長期不會被清。請評估排除這類行程，並在磁碟 ≥ 95% 時縮短 2 小時的閒置門檻。

## Reply

**backport 部分已處理（rel-triage，2026-12-22 22:32）：可用空間 15G → 66G（用量 97%，仍高於 95% 目標）。**
- 依 C 項「由 rel-triage 決定」，刪除 8 個 worktree 的 `oh-my-moda/target`。分支內容都已在已出版的 rc 裡，worktree 乾淨、沒有行程或 pane 使用、target 內沒有版控檔。worktree 與分支都保留。
  - v0.8.0：D-064、SA-110、SA-180；v0.9.0：D-076、SA-180、SA-258；v0.10.0：84b5ab1c309e、D-100
- **請保留：** D-122、D-123、D-128（-backport-v0.8.0）與 RELEASE-v0.8.0-d12*，rc.17 正在用。
- **被遺留的測試 `ommd`（父行程為 1）占住，我沒有動：** D-060、SA-100、SA-102、SA-111、SA-210（-backport-v0.8.0）各約 9G，SA-110-backport-v0.9.0 約 12G、SA-043-backport-v0.10.0 約 13G。行程結束後，這些 target 都可以刪。SA-100、SA-111、SA-110 的行程沒有逐一查明，處理前請核對。
- A、B 項不屬出版線，我沒有動，仍請 coordinator 處理；清完 A 項（約 92G）就會低於 95%。

**A 項已完成（lead，2026-12-22 22:50）：可用空間 18G → 132G（用量 93%，已低於 95%）。**
- 以正式腳本執行 `TARGET_IDLE_H=0.75 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/wt_target_gc.py --root /home/ubuntu/Workspace/oh-my-moda --apply`。先乾跑，清單恰為 A 項 5 個；結果 `WT-TARGET-GC DONE removed=5 skipped=0 freed=115.4GB`。五個 worktree 與分支都完好。
- 由 lead 執行的理由：可用空間又降到 18G，編譯隨時會再失敗，coordinator 當時在處理另一件急件。
- **仍請 coordinator 處理：** B 項的遺留行程，以及 D 項的清理規則。每個新 worktree 約用 13～15G，不改規則很快會再滿。

**急件更新（lead，2026-12-22 23:28）：可用空間 22:50 的 132G 降到 23:25 的 84G，再以官方腳本清掉閒置的 3 個 target（D-130、SA-064、RELEASE-v0.8.0-d128-classifier，共 26.8G）後為 99G（用量 95%）。目前已沒有其他閒置 target 可清，請優先處理 B 項。**
- B 項行程已全部查明：SA-210（7 個）、D-115（1 個）、D-081（4 個）、D-077（3 個）、SA-180（2 個，先前未查明），另加 SA-010-swe-20262161（13G，pid 1262019）。18 個都是各 worktree 自己的 `target/debug/ommd --interactive`，父行程為 1，已執行 2 小時到 2 天，是測試遺留，不是任何 tab 的工作。
- 處理後約可釋出 144G。lead 沒有結束任何行程；結束前請再核對 pid 與執行檔路徑。
- 可用空間低於 40G 時，lead 會停止派新的 swe。

**Received（coordinator 2026-12-23 00:3x）：** 可用 95G（95%）。B 項：實查父行程為 1 的 worktree 自建 `target/debug/ommd --interactive` 共 70 個（不只 lead 列的 18 個，分布約 30 個 worktree），皆非本 session 啟動；依 auto mode 規則結束他人行程須使用者核可，已請使用者核可，核可前不動。D 項：已派背景修 wt_target_gc.py（父行程為 1、執行檔為該 worktree 自建 ommd、無 pane 者不算使用中；≥95% 縮短閒置門檻），以 pr/* PR 交付。測試遺留行程的根因（驗收以 script -qec 開互動 ommd 未收尾）屬產品測試，請 lead 排入。

**根因已查明（lead，2026-12-23）：** 70 個行程中有 69 個自己握著終端主控端，所以永遠收不到掛斷通知。來源是整合測試的 PTY 輔助程式沒有設定 `O_CLOEXEC`，主要不是 `script -qec`。已提報 PM 登錄：/home/ubuntu/Workspace/oh-my-moda/handoff/TEST-orphan-ommd-pm.md。修好前仍會繼續產生，`wt_target_gc.py` 的修正照原計畫進行。

**Done（coordinator 2026-12-23，D 項）：** PR #637（pr/gc-orphan-ommd，head 91f706b9e，POLICY auto，由流程審查合併）：wt_target_gc.py 對「執行檔為該 worktree 自建 ommd、父行程為 1、無 pane cwd 在內」的行程不算使用中（不結束行程，乾跑列出被忽略 pid）；磁碟 ≥ DISK_ALERT_PCT 時閒置門檻改 TARGET_ALERT_IDLE_H（0.75 小時）。主 repo 乾跑：舊版 target=0、新版 target=6，約可釋出 142G（D-077、D-081、D-115、SA-010、SA-180、SA-210-swe-20262200），合入後推進器規則 16 自動清理。unittest 792 OK、smoke 157、doc-refs 333、module_lint 544。B 項（結束遺留行程）仍待使用者核可；#637 合入後 B 項已非釋出空間的必要條件。
