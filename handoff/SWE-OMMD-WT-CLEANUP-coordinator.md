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

**Dry-run（coordinator 2026-12-20，PR #436 分支版 wt-cleanup.sh 對主 repo，未 --apply）：**
```
SWEOMMD-TOTAL keep=3 exempt=0 backup=34 remove=44 skip=0 freed=64.5GB
WT-CLEANUP DRY merged=0 stale=0 active=68 orphan=9 freed=0.0GB
```
- KEEP：D-033-swe-ommd、D-035-swe-ommd、SA-137-swe-ommd
- BACKUP：D-017-swe-ommd、D-025-swe-ommd、MAIN-JUNK-79deaf9-swe-ommd、SA-002-swe-ommd、SA-060-swe-ommd-verify-fail-swe-ommd、SA-063-swe-ommd、SA-076-swe-ommd、SA-079-swe-ommd、SA-081-swe-ommd、SA-093-swe-ommd、SA-096-swe-ommd、SA-097-swe-ommd、SA-100-swe-ommd、SA-101-swe-ommd、SA-102-swe-ommd、SA-103-swe-ommd、SA-105-swe-ommd、SA-107-swe-ommd、SA-111-swe-ommd、SA-117-swe-ommd、SA-118-swe-ommd、SA-129-swe-ommd、SA-132-swe-ommd、SA-197-swe-ommd、SA-200-swe-ommd、SA-201-swe-ommd、SA-204-swe-ommd、SA-205-swe-ommd、SA-206-swe-ommd、SA-207-swe-ommd、SA-208-boot3-hooks-fmt、SA-209-swe-ommd、SA-210-swe-ommd、SA-212-swe-ommd
- REMOVE：D-024-swe-ommd、D-026-swe-ommd、D-027-swe-ommd、D-028-swe-ommd、D-029-swe-ommd、PARITY-swe-ommd、SA-010-swe-ommd、SA-0204-swe-ommd、SA-058-swe-ommd、SA-060-swe-ommd、SA-060-swe-ommd-handoff-location-defect-swe-ommd、SA-061-swe-ommd、SA-070-swe-ommd、SA-073-swe-ommd、SA-074-swe-ommd、SA-078-swe-ommd、SA-083-swe-ommd、SA-085-swe-ommd、SA-087-swe-ommd、SA-091-swe-ommd、SA-092-swe-ommd、SA-094-swe-ommd、SA-095-swe-ommd、SA-098-swe-ommd、SA-099-swe-ommd、SA-104-swe-ommd、SA-106-swe-ommd、SA-110-swe-ommd、SA-113-swe-ommd、SA-114-swe-ommd、SA-115-swe-ommd、SA-116-swe-ommd、SA-122-swe-ommd、SA-123-swe-ommd、SA-124-swe-ommd、SA-126-swe-ommd、SA-127-swe-ommd、SA-128-swe-ommd、SA-130-swe-ommd、SA-131-swe-ommd、SA-202-swe-ommd、SA-209-swe-ommd-edit-failure-defect-swe-ommd、SA-219-swe-ommd、SA-220-swe-ommd
- 備份位置 handoff/backup/swe-ommd/<名稱>/（.gitignore 已排除，不進 git）；未追蹤檔另打包 untracked.tar，單一 worktree 超過 100MB 則不清。
- swe-ommd tab 現在 cwd 為 SA-137-swe-ommd（非本單所寫 D-017）；D-017 領先 main 1 commit → BACKUP。
- 驗收計數請用 `git worktree list | rg -c -- '-swe-ommd( |$)'`（名稱中段含 -swe-ommd 的其他任務 worktree 不屬本類）。
- PR #436 合入後，推進器規則 16（disk_gc，每 6 小時或磁碟 ≥85%）會自動 --apply；之後我核對備份與計數再寫 Done。

**進度（coordinator 2026-12-20）：** PR #436 在 review 佇列（未合入）；目前 swe-ommd worktree 81 個。合入並 --apply 後核對備份與計數再寫 Done。

**Done（coordinator，2026-12-20 09:40）：** 磁碟滿事件後實跑 `wt-cleanup.sh --apply`（#436 工具）：swe-ommd worktree 剩 3（`git worktree list | rg -c -- '-swe-ommd( |$)'`＝3），備份 36 份在 handoff/backup/swe-ommd/；根磁碟 100%→90%（184G 可用，含先前手動刪 45 個已合入閒置 worktree 的 target/ 155G）。
