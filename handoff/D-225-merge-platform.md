**Task ID:** D-225
**PR:** #736 https://github.com/wusung/oh-my-moda/pull/736
**分支：** D-225-swe-20262343
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343
**Head：** 28031cf84fc3dd0b28fe57dc2e2a329081b9fad2
**標題：** D-225: Bash 工具改用 bash 執行，權限判定採相同解讀
**開立：** task_pr.py 2026-12-26 16:37:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-225
分支：`D-225-swe-20262343`
Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343`

## 本次修正（swe-20262476）

- 退回檔最後一段「與 main 衝突（head 9d73fcab7）」：HEAD 4a2cc4cc6 已含 main，衝突已於修正輪 6 解決，本輪未再 merge。
- 退回清單五例在 HEAD 上 deny `Bash(touch *)` 皆擋下（`${HOME:-'"'}`、索引內反引號 here-doc、啟用 extglob 的 `@( #)`、here-doc 反斜線接續分隔字、`A=1 ! a[1;touch PWN;b]`）。
- 新增回歸測試 `review_fail_cases_are_refused`（`crates/oh-my-moda-cli/tests/d225_bash_permissions.rs`），deny 與 ask 兩種清單皆驗證。
- 未列入回歸的兩例：`-p a[1;touch PWN;b]`、`-- a[1;touch PWN;b]`。以真正的 `bash -c` 實測不執行 `touch`，不屬於退回標準 1 的漏擋。

## 驗證

- `cargo check --workspace --tests`：EXIT 0。
- `cargo test --workspace --no-fail-fast`：4930 passed、0 failed、11 ignored，EXIT 0。
- `cargo test -p oh-my-moda-cli --test d225_bash_permissions`：6 passed。

## 本分支 commit（`git log --oneline main..HEAD`）

```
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
