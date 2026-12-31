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

### lead 定案（2026-12-31）

採建議 2，修在 `scripts/py/wt_in_use.py`；`swe-fix-start.sh` 不改。根因在共用函式，只改呼叫端的話，`herdr-prompt-guard.sh` 仍可能踩到同一個問題。

1. `under(path, base)`：`base` 為空字串時回 `False`。
2. 不要在收到空 `wt` 時整支直接回 rc 1：條件 1 的 `stask == taskid` 仍要比對，否則 swe-ommd 正在做同一個 Task ID 時會重複派工。
3. `scripts/tests/test_wt_in_use.py` 補三項：
   - 空 `wt`，有其他 pane 的 agent 在執行，swe-ommd 的 task 是別的 ID → rc 1（修正前會是 rc 0）。
   - 空 `wt`，swe-ommd 的 task 等於該 ID 且分頁還在 → rc 0。
   - 非空 `wt`，pane 的 cwd 在其下且 agent 在執行 → rc 0（已有同樣測試就不重複加）。

**負責：** coordinator，以 `pr/*` 分支送 PR。依據是 `reference/roles.md` 第 48 行：流程腳本、hooks、CI 設定由 coordinator 維護，一律送 PR。本單寫的「coordinator 不得自行改程式碼」指產品程式碼，不含流程腳本；lead 依第 60 行不寫腳本。

這次的 main 修正已改派既有 swe，PR #1063 審查已 PASS，不必等這項修正。

**Done：** 技術定案與指派完成；實作由 coordinator 的 PR 追蹤。
