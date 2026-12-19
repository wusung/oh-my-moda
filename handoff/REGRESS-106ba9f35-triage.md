**Task ID:** REGRESS-106ba9f35（驗收回歸：已驗收功能在部署 106ba9f35 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 106ba9f35（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-236be0e5b.md 中為 PASS 或未列）：SA-093。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-106ba9f35.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-106ba9f35-<swe>` 會自動 cherry-pick 到部署 106ba9f35 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**根因：** SA-093.sh 為新驗收腳本（`git diff 236be0e5b..106ba9f35` 顯示 `new file mode 100644`，236be0e5b 不存在），非舊功能回歸，於 106ba9f35 首次執行即 TIMEOUT（300s，exit 124）。根因非 ommd 程式碼缺陷：

1. 模型端點（127.0.0.1:4000）在該環境不可靠：`run_ommd` 的 7 次模型呼叫各自帶 `timeout 60`，端點回應慢或無回應時，腳本整體超過 300s QA 逾時。同批次 SA-001/SA-092/SA-200 同樣出現 HTTP 402／網路錯誤，屬環境問題。
2. ommd 啟動時未偵測到 bwrap/socat，輸出「NO sandbox and NO path isolation」降級警告，以無沙箱模式運行。`sandbox.rs` 降級邏輯正確（FR-073-08，`bash_deny_reason()` 回傳 `None` 不攔截任何命令），非程式缺陷。
3. `is_endpoint_down()` 僅比對 `HTTP 402\|錢包餘額不足\|litellm.APIError\|Insuf`，未涵蓋「僅輸出警告、無模型回應」的情況，故不觸發 SKIP，導致 FAIL/TIMEOUT。

**歸屬：** 非 ommd 程式缺陷，屬驗收腳本／部署環境問題。sandbox.rs 實作正確，不需修改 ommd 程式碼。SA-093 需模型端點正常且 bwrap/socat 可用才能正確驗證沙箱隔離；當前部署環境兩者皆不可用。

**裁決：** **不需修：** SA-093 是新驗收腳本，失敗原因為模型端點不可靠且環境無 bwrap/socat，屬腳本／環境限制而非 ommd 實作缺陷。不派 rel-swe，不登錄 ommd defect。建議 qa 將 `is_endpoint_down()` 擴充為偵測「無模型回應 + sandbox unavailable 警告」時標記 SKIP，或於安裝 bwrap/socat 且模型端點正常的環境重培。

**交接單絕對路徑：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-106ba9f35-triage.md`

**預計驗證方式：** 在安裝 bwrap/socat 且模型端點正常的沙盒中重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-093.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`，預期各 AC 檢查可通過或正確 SKIP。
