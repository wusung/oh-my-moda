**Task ID:** D-393
**PR:** #1199 https://github.com/wusung/oh-my-moda/pull/1199
**分支：** D-393-swe-20262842
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842
**Head：** 7916aca27a8160712b0e231f417d104741f73dd2
**標題：** Grep 尊重 head_limit 與 -i（case_insensitive）
**暫緩合併：** lead 審查退回：PR 1 範圍未完成、參數名稱錯誤（見 D-393-lead.md）；補齊並經 lead 審查通過後移除本行
**開立：** task_pr.py 2027-01-01 08:56:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-393: Grep 尊重 head_limit 與 -i（case_insensitive）

## 變更
- `crates/oh-my-moda-agent/src/tool/grep.rs`：新增 `head_limit`（預設 250，0＝不限）與 `case_insensitive`（-i）參數；達到上限時截斷並附 pagination notes。
- `crates/oh-my-moda-agent/src/tool/grep/tests.rs`：新增 4 支測試（head_limit 上限、case_insensitive、head_limit=0 不限、預設 250）。
- `docs/notes/swe/D-393.md`：做法與測試結果。

## 驗收
- AC-250-06-01（head_limit 上限 + 行號）：PASS
- AC-250-06-02（-i 不區分大小寫）：PASS
- module_lint.py：MODULE-LINT OK（baseline 未調高）
- quick_test.py test oh-my-moda-agent grep --lib：QUICK PASS（18 passed）

## Commit
7916aca27a（D-393-swe-20262842）

TASKPR OPEN
