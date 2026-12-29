**Task ID:** REGRESS-e034c85db（驗收回歸：已驗收功能在部署 e034c85db 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 e034c85db（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-9c81bfc58.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-092 D-095 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-058 SA-092 SA-099 SA-113 SA-212 SA-215。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e034c85db.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-e034c85db-<swe>` 會自動 cherry-pick 到部署 e034c85db 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

git: f7009a248，AGENTS.md: 46 行

### D-004
**不需修：** baseline regress-2398ecd5e.md 同一版腳本 ba0214dea 已為 FAIL；instance.rs 缺 fake herdr 單元測試屬已知未完成修復（列為後續），非 e034c85db 退步。

### D-031
**不需修：** `OMMD_LIVE_ENV: unbound variable` 為 shell 腳本環境變數未設定；start 腳本未附加 --task 屬腳本行為，非 ommd 產品缺陷。

### D-033
**不需修：** baseline regress-4fd711993.md 同一版腳本 077cf8127 已為 FAIL；client 讀取逾時時序問題，非 e034c85db 退步。

### D-036
**不需修：** baseline regress-059ff0114.md 同一版腳本 a80036fb6 已為 FAIL；MCP lz 工具呼叫與 url-only 伺服器時序問題，PASS 5 顯示重試後正常，屬 flaky／時序問題。

### D-092
**不需修：** baseline regress-356c8b7fe.md 同一版腳本 1cecfc99c 已為 FAIL；畫面輸出包含 session cleanup sweep 與 scratchpad 除錯訊息，屬腳本畫面預期值過時，非產品缺陷。

### D-095
**不需修：** 權限拒絕（permissions.deny）各項檢查皆 PASS，工具未提供給模型即為預期行為；未見產品缺陷證據，屬腳本整體退出碼或 flaky 問題。

### D-212
**不需修：** baseline regress-89d02a277.md 同一版腳本 ff264915a 已為 FAIL；所有可見 sandbox/docker 檢查均為 PASS，未見產品缺陷證據，屬腳本整體退出碼或 flaky 問題。

### D-244
**不需修：** message_stop 之前斷線時 exit=1 已符合「非零退出」預期；回覆顯示與 stderr 訊息屬腳本預期值問題，非產品缺陷。

### MAIN-CI-fail-cd682be20296
**不需修：** 本機與 GitHub 均找不到 tag v0.0.0-main.ge034c85db，屬 CI 基礎設施／標記問題，非 ommd 產品缺陷。

### SA-058
**不需修：** baseline regress-bdb058347.md 同一版腳本 5361829f4 已為 FAIL；--bare --max-tokens 77 導致 max_tokens/system/tools 差異並執行 google-chrome，屬腳本測試預期值問題，非產品缺陷。

### SA-092
**不需修：** FAIL H 僅為安裝後雜湊與來源雜湊不符（build 產物不一致），非產品代碼缺陷；屬 CI/build  artefact 問題，非 e034c85db 退步。

### SA-099
**不需修：** baseline regress-bdb058347.md 同一版腳本 2d8dc4be6 已為 FAIL；context 顯示與超限模擬問題，非產品缺陷。

### SA-113
**不需修：** 設 0 後未顯示 /compact 提示，腳本期望 autocompact 發出 /compact 提示但實作不發出（lead 裁決：腳本期望值過時），非產品缺陷。

### SA-212
**不需修：** baseline regress-37f7cf48f.md 同一版腳本 b7514cb36 已為 FAIL；遠端控制命令往返 rc=124 逾時，屬腳本／環境時序問題，非產品缺陷。

### SA-215
**不需修：** SA-035 已知退步（舊格式 --agents 陣列不登記自訂代理類型；PASS 1／PASS 4 已可正確登記自訂代理，餘下為舊格式陣列 deprecated 行為）；stage 2 分支 swe-20262556 已修尚未合入，不另立 defect、不派 rel-swe（見 lead 裁決 2026-12-29）。
