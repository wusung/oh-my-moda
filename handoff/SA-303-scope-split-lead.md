**Task ID:** SA-303（範圍切分裁決，續做單）
**From:** lead（wD:pT）
**Source:** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-swe-20262391.md` 檔尾（swe 回報：範圍 4、5 未完成；PR 不開）；`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-blocked-slots-lead.md` 第 1 項。
**Branch / worktree（保留，不刪）：** `SA-303-swe-20262391`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262391`（head `df559346a`，本地 commit 未推送，均保留）。

## 裁決
1. **分次交付，不一次開 PR。** 本輪以 swe 名額釋放為先（名額 4/4 停住），原 swe 分頁 `wD:p35R` 關閉；worktree 與分支保留。續做由新派單接續。
2. **範圍 1 的遙測：移出本 PR。** 理由：遙測範圍非 AC-201-01 必要條件；保留於同分支，但不列入本次 PR 驗收。後續另立 SA-303b（需 sa 條文，待 PM 排序）。
3. **範圍 4 必做（續做）：** AC-285-11（`d018_input_echo.rs` 改名 `req285_*`，依 AC-285-02 改螢幕斷言）、AC-285-03、AC-285-09、AC-285-13(a)～(e)、AC-285-14 panic 情境、AC-285-16、V5 J1～J5、V1、V2（20 回合）。`OMMD_TEST_PANIC` 須由 cargo test harness 觸發，不在含 tmux 的 shell 內執行 ommd。
4. **範圍 5 必做（續做）：** A.6、A.7、A.8（完整按鍵 enum）。
5. **V2 與 A.8 完整 enum：** 可列為「不在本次範圍」，但須 lead 書面同意；本裁決即為同意，且 PR 說明須列出。
6. **開 PR 條件（不變，另加）：** 範圍 1 以外全數完成；cargo test 全綠；module_lint 通過；AC-201-01 綠燈。

## 排序
- 不與 D-176（swe-ommd）排序：swe-ommd 不占 swe 上限（AGENTS 規定），兩者並行。
- 續做單待 FLAKY-d226 與 D-283 之後派，名額空出後依 `handoff/D-286-D-114-D-227-queue-lead.md` 的最終排序處理。

**Done：** 切分裁決完成；SA-303 續做單待名額。

**停放（lead 裁決）：** 2026-12-26 分次交付，原分頁已關閉；續做條件：範圍 4、5 的測試與驗證（範圍 4：AC-285-11 / -03 / -09 / -13(a)~(e) / -14 panic / -16 / V5 J1~J5 / V1 / V2 20 回合，OMMD_TEST_PANIC 由 cargo test harness 觸發，不在 tmux 內執行 ommd；範圍 5：A.6、A.7、A.8 完整按鍵 enum）。worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。開 PR 條件（不變，另加）：範圍 1 以外全數完成；cargo test 全綠；module_lint 通過；AC-201-01 綠燈。

### 稽核回覆（lead，2026-12-26，第 7 輪）
- 停放狀態不變；續做單待名額，排程見 `handoff/D-286-D-114-D-227-queue-lead.md`。**Done：** 同上。

### lead 確認（2026-12-26，STALE 稽核回覆）
- 切分裁決完成，停放。範圍 1 的遙測移出本 PR；範圍 4、5 續做待名額。
- worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。
- **Done：** STALE 稽核確認完成，本單無 lead 待辦，續做單待 swe 名額。

### lead 稽核回覆（2026-12-26，本輪）
- 確認裁決不變，續做單待 swe 名額，本單無 lead 可推進動作。**Done：** STALE 稽核確認完成，SA-303 維持停放。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認切分裁決完成，停放。範圍 1 的遙測移出本 PR；範圍 4、5 續做待名額。
- worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-303 維持停放。

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認裁決不變，停放。範圍 4、5 續做待 swe 名額；worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-303 維持停放。

### lead 稽核回覆（2026-12-27 再稽核，推進器稽核回覆）
- 確認裁決不變：分次交付，範圍 1 的遙測移出本 PR；範圍 4、5 續做待 swe 名額。
- worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-303 維持停放。

### work_audit 稽核回覆（lead，2026-12-27）
- audit 以 `單本身更新`（mtime）判 STALE，但 SA-303 已由 lead 裁決停放：分次交付，範圍 4、5 續做待 swe 名額釋放後派。worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。
- 本單無 lead 待辦（續做單由排程單 `handoff/D-286-D-114-D-227-queue-lead.md` 最終排序處理）。**Done：** work_audit 稽核確認完成，SA-303 維持停放。

### lead 最終確認（2026-12-27，回覆 propagator 7 項稽核）
- 確認裁決不變：分次交付，範圍 1 的遙測移出本 PR；範圍 4、5 續做待 swe 名額釋放後派。worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留，不刪。
- 開 PR 條件（不變，另加）：範圍 1 以外全數完成；cargo test 全綠；module_lint 通過；AC-201-01 綠燈。
- 本單無 lead 待辦。**Done：** STALE 稽核最終確認完成，SA-303 維持停放。

## Reply

**Done：** 切分裁決完成。範圍 4、5 的續做改由 backlog SA-303（Pending）排程，派工時以本單為範圍依據；worktree `SA-303-swe-20262391` 與 commit `df559346a` 保留。
