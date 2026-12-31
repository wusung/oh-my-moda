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

**Done：** 技術定案與指派完成；實作已完成，PR 送出受阻於 git-guard hook，需使用者在終端機以 plain `claude` 執行。

### 實作（coordinator，2026-12-31）

1. `scripts/py/wt_in_use.py`：`under(path, base)` base 為空字串時回 `False`（檔案第 50-55 行）。
2. `scripts/tests/test_wt_in_use.py`：補情況 6、7（空 wt：task 不同→rc 1；task 相同→rc 0）。7 測試全過。
3. `swe-fix-start.sh`：不改（依 lead 定案）。

### PR 分支（待送出）

- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/pr-wt-in-use-under-empty-base`
- branch：`pr/wt-in-use-under-empty-base`，commit `301c0a8c8`
- 只包含兩個檔：`scripts/py/wt_in_use.py`、`scripts/tests/test_wt_in_use.py`
- 說明檔：`/tmp/claude-1000/pr-wt-in-use-under-empty-base.md`
- 執行：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/wt-in-use-under-empty-base "wt_in_use: under() base 空時回 False，避免 MAIN-CI-fail-* 無 worktree 時誤判佔用" /tmp/claude-1000/pr-wt-in-use-under-empty-base.md`

### 受阻說明

本 session 的 Claude Code 進程環境固定 `ANTHROPIC_BASE_URL=http://127.0.0.1:4000`，`scripts/hooks/git-guard.sh` 第 148 行會攔截任何含 `pr-open.sh` 的 Bash 命令（`is_agent_session` 回 true）。`env -u` 只影響子行程，不影響 hook 執行所在進程，故無法從本 session 直接執行 `pr-open.sh`。請使用者在終端機以 plain `claude` 執行上述 `pr-open.sh` 指令（工作目錄可為 worktree 或主 tree）。

推進器規則 10b-pr 會自動開 review tab 審查；PASS＋auto 由 platform 以 `pr-merge.sh` 經 `pr-land.sh` 合併。此 PR 不動到產品程式碼（`is_code_path` 只認 crates/、Cargo*、*.rs），不屬 user-merge 路徑。

這次的 main 修正已改派既有 swe，PR #1063 審查已 PASS，不必等這項修正。

**Done：** 實作完成，PR 分支已就緒；`pr-open.sh` 送出需使用者在終端機以 plain `claude` 執行。
