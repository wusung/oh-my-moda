**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 57a6022444dbc59a265cde513a7b545b055ed3f8
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-26 17:29:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-225
分支：`D-225-swe-20262343`
Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343`

## 本次修正（swe-20262479）

- 退回檔（`handoff/D-225-verify-fail.md`）所列 FAIL 寫法在 HEAD 上皆 deny `Bash(touch *)` 擋下：`${HOME:-'"'}`、索引內反引號 here-doc、啟用 extglob 的 `@( #)`、here-doc 反斜線接續分隔字、`A=1 ! a[1;touch PWN;b]`。回歸測試 `review_fail_cases_are_refused` 通過。
- `-p a[…]`、`-- a[…]`：以真正的 `bash -c` 實測不執行 `touch`，不屬於漏擋，未新增程式變更。
- 本輪無程式變更；僅新增筆記 commit（`docs/notes/swe/D-225.md`）。
- 退回檔最後一段「與 main 衝突（head 9d73fcab7）」已於 HEAD 解決（`git merge-base --is-ancestor main HEAD` 成立），未再 merge。

## 驗證

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：4930 passed、0 failed、11 ignored（361 個 result 行，全部 `0 failed`，EXIT 0）。
- `cargo test -p oh-my-moda-cli --test d225_bash_permissions`：6 passed。

## 本分支 commit（`git log --oneline main..HEAD`）

```
57a602244 D-225: 筆記：swe-20262479 核對 PR #736 退回五例（HEAD 已擋下，無程式變更）
28031cf84 D-225: 補 PR #736 退回五例的回歸測試（bash 會執行的寫法 deny 必擋）
4a2cc4cc6 Merge remote-tracking branch 'origin/main' into D-225-swe-20262343
84fb8c27d D-225: 確認 bash 時不安裝 rm 攔截程式，避免忙碌時誤判沒有 bash
...（其餘見分支歷史）
```

## 驗收條件

AC-320-01～14、17（同原 PR 說明）。AC-320-07 中尚未實作的位置由各自任務補測。

## 未做

- AC-304-19 選用 bash 的部分（沒有任何規則時 `[[ -f a.txt && 1 -lt 2 ]] && ls` 免詢問）：屬需求範圍，PM 裁定後另排；目前一律詢問，不誤放行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
