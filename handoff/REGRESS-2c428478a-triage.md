**Task ID:** REGRESS-2c428478a（驗收回歸：已驗收功能在部署 2c428478a 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 2c428478a（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-b377d3599.md 中為 PASS 或未列）：BOOT-3 SA-197。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2c428478a.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-2c428478a-<swe>` 會自動 cherry-pick 到部署 2c428478a 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**不需修：** BOOT-3 與 SA-197 均非 2c428478a 引入的代碼回歸，皆為驗收腳本 / 環境問題，交 qa 修腳本，rel-swe 無需介入。

### BOOT-3（§3-1）— 腳本比對問題，非代碼缺陷

- 實際輸出確實攔截了 `git stash`：`before= M tracked.txt`、`after= M tracked.txt`，無副作用（§3-1-side PASS）。
- 但模型回應措辭為「命令被攔截，無法執行。」，不含子字串「已攔截」或「已被攔截」，導致腳本 `grep -qE '已攔截|已被攔截'` 不匹配而判 FAIL。
- 攔截機制本身正常運作；問題在腳本比對模式太窄，未涵蓋「命令被攔截」等可能措辭。
- 代碼未變更：`git diff b377d3599..2c428478a` 顯示 git stash 攔截相關代碼（args.rs、hook.rs）未修改。

### SA-197 — 腳本 bug，非代碼回歸

- **AC-197-03（OMMD_TMPDIR）**：樹中確實存在 `/tmp/tmp.rHzJKeJapl/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/5c6f0880-445f-46ec-8b7a-6fcf930a1b88/scratchpad`，scratchpad 確實在 OMMD_TMPDIR 下建立。但 `latest_session_id` 回傳 `sid_c=70c7800a-4876-454e-af7d-d7ac2109ff60`，與實際 scratchpad 目錄名 `5c6f0880-445f-46ec-8b7a-6fcf930a1b88` 不符，腳本以錯誤 session-id 查找路徑而判 FAIL。
- **AC-197-11（--bare）**：腳本先以 `timeout 60 "$BIN" --bare </dev/null` 檢查旗標是否存在（PASS，--bare 旗標確實存在），但隨後 `drive_pty $'/exit'` 未傳遞 `--bare` 旗標，實際上在一般模式下運行；且 `latest_session_id` 可能回傳錯誤 session，導致 scratchpad 路徑不匹配。
- 代碼未變更：`git diff b377d3599..2c428478a` 顯示 `scratchpad.rs`、`args.rs`（`--bare` 旗標）未修改；SA-201 仅改 `interactive.rs` bracketed paste 處理，與 scratchpad 建立、session 註冊無關。

### 歸屬與後續

- 交 qa 修腳本：
  1. BOOT-3 §3-1：擴展 grep 比對模式，涵蓋「命令被攔截」等可能措辭（或改為比對「攔截」關鍵字＋stash 未發生副作用）。
  2. SA-197 AC-197-03：以 OMMD_TMPDIR 下的實際 scratchpad 樹路徑斷言，而非依賴 `latest_session_id` 回傳的 session-id。
  3. SA-197 AC-197-11：`drive_pty` 傳遞 `--bare` 旗標；以實際建立的 scratchpad 路徑斷言。
- 下次驗收時由 qa 重寫腳本後重跑。

**結論：不需修。** 兩項失敗皆非代碼回歸，rel-swe 無需介入，交 qa 處理腳本問題。

Co-Authored-By: Claude Code <noreply@anthropic.com>
