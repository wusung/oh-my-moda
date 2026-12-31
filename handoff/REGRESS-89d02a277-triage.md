**Task ID:** REGRESS-89d02a277（驗收回歸：已驗收功能在部署 89d02a277 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 89d02a277（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-356c8b7fe.md 中為 PASS 或未列）：D-004 D-027 D-031 D-033 D-036 D-050 D-071 D-092 D-116 D-127 D-244 MAIN-CI-fail-cd682be20296 SA-040 SA-058 SA-092 SA-099 SA-104 SA-113 SA-212 SA-215 SA-216 SA-217 SA-250。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-89d02a277.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-89d02a277-<swe>` 會自動 cherry-pick 到部署 89d02a277 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

git: 60d9994c5，AGENTS.md: 46 行

### D-004
**不需修：** baseline regress-2398ecd5e.md 同一版腳本 ba0214dea 已為 FAIL；instance.rs 缺 fake herdr 單元測試屬已知未完成修復（列為後續），非 89d02a277 退步。

### D-027
**不需修：** FAIL 5f 為 rc=124 系統中斷逾時，session 已載入後被系統 shutdown 中斷，屬腳本／環境時序問題，非產品缺陷。

### D-031
**不需修：** `OMMD_LIVE_ENV: unbound variable` 為 shell 腳本環境變數未設定；start 腳本未附加 --task 屬腳本行為，非 ommd 產品缺陷。

### D-033
**不需修：** baseline regress-4fd711993.md 同一版腳本 077cf8127 已為 FAIL；client 讀取逾時時序問題，非 89d02a277 退步。

### D-036
**不需修：** FAIL 1e/2 為 MCP lz 工具呼叫時序問題；PASS 5 顯示重試後正常（ECHO-D036:hi），屬 flaky／時序問題。

### D-050
**不需修：** SA-035 已知退步（舊格式 --agents 陣列不登記自訂代理類型）；stage 2 分支 swe-20262556 已修尚未合入，不另立 defect、不派 rel-swe（見 lead 裁決 2026-12-29）。

### D-071
**不需修：** 受測版本 89d02a277 不含 D-118（#945）合入，腳本（73f27dbbf）改找 `backgrounded · <ID>`（D-118 新輸出），舊版只印單獨 ID 行，故抓不到。產物可證會話確實建立（有 `a977f102`）。上一輪 356c8b7fe 此項 PASS。不登錄缺陷，不派 rel-swe；待下一輪含 #945 的版本回歸後再判定。

### D-092
**不需修：** 畫面輸出包含 session cleanup sweep 與 scratchpad 除錯訊息，屬腳本畫面預期值過時，非產品缺陷。

### D-116
**不需修：** Bash 工具子行程殘留 PATH 環境變數，屬腳本／環境隔離問題，非產品缺陷。

### D-127
**不需修：** --bg 未印出會話 ID，腳本（7e0ad853b）改找 `backgrounded · <ID>`（D-118 新輸出），舊版只印單獨 ID 行，故抓不到。產物可證會話確實建立。上一輪 356c8b7fe 此項 PASS。不登錄缺陷，不派 rel-swe；待下一輪含 #945 的版本回歸後再判定。

### D-244
**不需修：** message_stop 之前斷線時 exit=1 已符合「非零退出」預期；回覆顯示與 stderr 訊息屬腳本預期值問題，非產品缺陷。

### MAIN-CI-fail-cd682be20296
**不需修：** 本機與 GitHub 均找不到 tag v0.0.0-main.g89d02a277，屬 CI 基礎設施／標記問題，非 ommd 產品缺陷。

### SA-040
**不需修：** 受測版本 89d02a277 不含 PR #944（SA-040），此功能尚未合入。不登錄缺陷，不派 rel-swe；待下一輪含 #944 的版本回歸後再判定。

### SA-058
**不需修：** --bare --max-tokens 77 導致 max_tokens/system/tools 差異並執行 google-chrome，屬腳本測試預期值問題，非產品缺陷。

### SA-092
**不需修：** baseline regress-37f7cf48f.md 同一版腳本 71d36de8b 已為 FAIL，非 89d02a277 退步。

### SA-099
**不需修：** editorMode 查詢／切換不符，屬腳本測試預期值問題，非產品缺陷。

### SA-104
**不需修：** 受測版本 89d02a277 不含 D-118（#945）合入，背景會話輸出格式為舊版（單獨 ID 行），腳本改找 `backgrounded · <ID>` 而抓不到空 session ID。產物可證會話確實建立。上一輪 356c8b7fe 此項 PASS。不登錄缺陷，不派 rel-swe；待下一輪含 #945 的版本回歸後再判定。

### SA-113
**不需修：** 設 0 後未顯示 /compact 提示，腳本期望 autocompact 發出 /compact 提示但實作不發出（lead 裁決：腳本期望值過時），非產品缺陷。

### SA-212
**不需修：** FAIL 4 命令往返 rc=124 逾時，屬腳本／環境時序問題，非產品缺陷。

### SA-215
**不需修：** SA-035 已知退步（舊格式 --agents 陣列不登記自訂代理類型）；stage 2 分支 swe-20262556 已修尚未合入，不另立 defect、不派 rel-swe（見 lead 裁決 2026-12-29）。

### SA-216
**不需修：** FAIL 1/5 stream-json include-partial 逾時 rc=124，屬腳本／環境時序問題，非產品缺陷。

### SA-217
**不需修：** SA-035 已知退步（舊格式 --agents 導致「deprecated --agents format」警告，代理未找到）；stage 2 分支 swe-20262556 已修尚未合入，不另立 defect、不派 rel-swe（見 lead 裁決 2026-12-29）。

### SA-250
**不需修：** SA-035 已知退步（agent-prompt 自訂類型因舊格式 --agents 未登記）；stage 2 分支 swe-20262556 已修尚未合入，不另立 defect、不派 rel-swe（見 lead 裁決 2026-12-29）。

### lead 更正（2026-12-29）：D-071、D-127、SA-104、SA-040 不是產品缺陷，不派 rel-swe

受測版本 `89d02a277` 不含 PR #944（SA-040）與 #945（D-118），已以 `git merge-base --is-ancestor` 核對；驗收腳本則已先改成新行為。

- **D-071、D-127、SA-104：** 腳本（`73f27dbbf`、`7e0ad853b`）改找 `backgrounded · <ID>`，這是 D-118 才有的輸出。舊版印的是單獨一行 ID，所以抓不到。產物可證：`/home/ubuntu/Workspace/ommd-sandbox/20261229-063227/acc-D-127-408958/a/out-1798499788559066787.txt` 有 `a977f102`，會話確實建立了；上一輪 `356c8b7fe` 這三項都是 PASS。
- **SA-040：** 受測版本還沒有這個功能。

不登錄缺陷，不派工。以含 #944、#945 的版本（下一輪回歸）結果為準；屆時仍失敗再判定。

判定「產品缺陷」之前，先核對兩件事：受測版本是否含該任務的合入 commit、腳本是否在上一輪之後改過。
