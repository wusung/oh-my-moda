# PROC：swe-fix-start.sh MAIN-CI-fail-* 無 worktree 時以空 wt 呼叫 wt_in_use.py 被誤判為佔用

**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**優先：** 高（擋住 main CI 修正派工）

## 事實

- `scripts/swe-fix-start.sh` 處理 `MAIN-CI-fail-*` 時，沒有現成 worktree：line 21 `wt=$(mr_wt "$mr" "$id")` 為空，line 22 `[[ $id == MAIN-CI-fail-* ]] && mf=1` 讓流程繼續（`[ -n "$wt$mf" ]` 成立）。
- line 25 以空的 `$wt` 呼叫 `scripts/py/wt_in_use.py --root "$ROOT" "$wt" "$id"`。
- `wt_in_use.py` 的 `under(path, base)`（`scripts/py/wt_in_use.py:50`）：`base=""` 時，`path.startswith("" + "/")` 即 `path.startswith("/")`，對任何絕對路徑皆為 True → 任何有 agent 在執行的 pane 都會被誤判為「正在用該 worktree」。
- 結果：`wt_in_use.py` 回 rc 0 → `SWE-FIX SKIP`（patrol.log 10:04:14，MAIN-CI-fail-39782aaff0a6），main 壞掉時無法派出修正 swe。

## 根因

`wt_in_use.py` 接收空 `wt` 時不應執行 pane cwd 檢查；`under(path, "")` 對所有絕對路徑回傳 True，造成誤判。

## 請處理

由 lead 裁決修法建議，並指派負責角色實作：

1. 在 `swe-fix-start.sh` 對 `MAIN-CI-fail-*`（`wt` 為空、worktree 尚未建立）時，略過 `wt_in_use.py` 佔用檢查；worktree 由後續 `main_broken.py fix-worktree` 建立（line 42）。
2. 或在 `wt_in_use.py` 收到空 `wt` 時直接回 rc 1（可用）。

此為流程腳本修改，屬 coordinator 不得自行改程式碼的範圍。lead 定案後，由相關角色以 PR 送 `scripts/swe-fix-start.sh` 與 `scripts/py/wt_in_use.py` 的修改。

## Reply

（供 lead 裁決與指派後填寫）
