**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 790e660bd0638222ba0e282380032bd3426c8d64
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-26 18:46:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Bash 工具改用 bash 執行，權限判定同時改為 bash 的解讀（REQ-320 第一批，FR-320-01～10）。

- Task ID：D-225
- 分支：`D-225-swe-20262343`
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
- swe-20262483 重驗（2026-12-26）

## 本次修正

- **程式碼：無改動。** 退回檔最後一段（head 57a6022444）的缺陷「`$'…'` 寫在 `${…}` 內不解碼」已於 `39a977dae`（修正輪 7）修正，HEAD 含此修正；PR head 與本分支 HEAD 相同（修正前 `dc9e0c064`）。
- **驗證：** `echo ${HOME:$'a[\x24(touch x)]'}` 等案例列在 `reevaluated.rs` 的 `DIRECT`，`review_fail_cases_are_refused` 收錄退回的可執行寫法。
- **筆記：** `docs/notes/swe/D-225.md` 新增 `## 2026-12-26 swe-20262483`（commit `790e660bd`）。

## 本機測試

- `cargo check --workspace --tests`：通過（僅既有 warning）。
- `cargo test --workspace --no-fail-fast`：EXIT 101；passed 4932、failed 2、ignored 11。
  - `ctrl_c_interrupts_the_command`（d187_proc_environ）：逾時，單獨重跑通過。
  - `rm_guard::install::tests::only_old_unused_versions_are_removed`：`assert !used.exists()` 失敗，單獨重跑通過。
  - 兩者皆為負載下的不穩定，與本輪無程式改動；CI 為最終判定。

## 退回項目逐條

- 退回檔所列各 head（57a6022 以前）的 FAIL 項目：皆已在 HEAD 修正，見 `docs/notes/swe/D-225.md` 歷輪紀錄。
- 本輪未實作：無（範圍內無新退回項目）。

## 驗收條件

AC-320-01～14、17（見 `handoff/D-225-merge-platform.md`）。AC-320-07 中尚未實作的位置由各自任務補測；AC-304-19 選用 bash 部分未做（已於原 PR 說明列為未做，建議另立任務）。

## 本分支 commits（main..HEAD）

```
790e660bd D-225: 筆記（swe-20262483 重驗：退回項目已於 39a977dae 修正）
dc9e0c064 Merge remote-tracking branch 'origin/main' into D-225-swe-20262343
39a977dae D-225: 算式與 ${…} 內的 $'…' 先解碼再找命令替換
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #736 574605fa58810bc5cbd5341e9a8aa424ad14b090（pr_merge.py）
