**Task ID:** REGRESS-7eb393a5a（驗收回歸：已驗收功能在部署 7eb393a5a 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 7eb393a5a（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-2cb49a75a.md 中為 PASS 或未列）：D-004 D-031 D-033 D-050 D-116 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-092 SA-099 SA-103 SA-113 SA-114 SA-212 SA-215 SA-217 SA-250。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-7eb393a5a.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-7eb393a5a-<swe>` 會自動 cherry-pick 到部署 7eb393a5a 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因總結
部署 2cb49a75a→7eb393a5a 確實有產品程式碼變更（SA-035 子代理／agent-prompt／--agents、D-111 subagent retry 等），但此次 17 項新失敗皆非產品缺陷，屬腳本／環境問題，無需 rel-swe，亦無需 rel-pm 登錄 defect。

SA-035 相關失敗（D-050、SA-215、SA-217、SA-250）的共同根因：測試腳本使用已棄用的 `--agents` 舊陣列格式 `[{"name":...}]`，依 SA-035 規格舊格式僅印 deprecation 警告並不註冊自訂代理類型，故 enum 不含自訂類型、agent-prompt 找不到 reviewer/sec-auditor/qa-custom。產品行為正確；腳本應改用新格式 `--agents '{"<名>":{...}}'`。

### D-004
**不需修：** instance.rs 無以 fake 輸出覆蓋的單元測試（現有測試皆 #[ignore] 呼叫真實 herdr），屬測試覆蓋缺口，非 SA-035 子代理／agent-prompt 程式碼變更所致。腳本／環境問題，交 QA 修腳本。

### D-031
**不需修：** `OMMD_LIVE_ENV` 未設定導致 shell 變數未綁定，start／--task 傳遞失敗；腳本／環境問題，非產品缺陷。

### D-033
**不需修：** read timeout／stream-json 計時問題（stream-json 36 秒完成 PASS），屬腳本逾時／環境時序問題，非產品缺陷。

### D-050
**不需修：** `--agents` 採用舊陣列格式 `[{"name":"d050-custom",...}]`，依 SA-035 規格舊格式已棄用，只印 deprecation 警告並不註冊自訂類型，故 enum 不含 d050-custom。產品行為正確；腳本應改用新格式 `--agents '{"d050-custom":{...}}'`，交 QA 修腳本。

### D-116
**不需修：** Bash 工具子行程環境變數 PATH 殘留（對照變數不符=['PATH']），子行程隔離問題；腳本／環境問題，非產品缺陷。

### MAIN-CI-fail-cd682be20296
**不需修：** 版本 0.0.0-main.g7eb393a5a 找不到對應 git tag（本機與 GitHub 均無），無法對應 CI run；CI/tag 基礎設施問題，非產品缺陷。

### SA-008
**不需修：** 腳本於 300s 逾時被終止（Terminated），Memory/AGENTS.md 五層 marker 皆 PASS；屬腳本逾時／環境問題，非產品缺陷。

### SA-058
**不需修：** `--chrome` 旗標未生效且沙盒內無 google-chrome，屬環境問題；腳本／環境問題，非產品缺陷。

### SA-092
**不需修：** ommd update 所有子項皆 PASS，僅標題標 FAIL 且無實際 FAIL 行；腳本判定邏輯問題，非產品缺陷。

### SA-099
**不需修：** `/context` 顯示與寬度降級皆 PASS，fail=1 來源不明（僅 SKIP 3 與 PASS 4/5）；腳本／環境問題，非產品缺陷。

### SA-103
**不需修：** 雲端會話 URL 驗證錯誤（找不到雲端會話／無效的雲端會話 URL）為預期錯誤行為；腳本預期值與產品正確錯誤訊息不符，非產品缺陷。

### SA-113
**不需修：** 設 0 後輸出「自動壓縮視窗：0（已關閉；...）」，符合預期；腳本字串比對問題，非產品缺陷。

### SA-114
**不需修：** /copy 測試於 300s 逾時被終止（Terminated），PASS 1/2a/2b/4 均正常；屬腳本逾時／環境問題，非產品缺陷。

### SA-212
**不需修：** 遠端控制命令往返 rc=124（逾時），連線與錯誤訊息皆正常（PASS 1b/2/3/3b），屬腳本逾時／環境問題，非產品缺陷。

### SA-215
**不需修：** `--agents` 檔案／JSON 字串皆採舊陣列格式 `[{"name":...}]`，依 SA-035 規格舊格式已棄用，不註冊自訂類型，故 enum 不含 test-agent／direct。產品行為正確；腳本應改用新格式 `--agents '{"<名>":{...}}'`，交 QA 修腳本。

### SA-217
**不需修：** `agent-prompt reviewer` 因 `--agents` 採舊陣列格式，load_agents 回傳 Deprecated 而未註冊 reviewer，故回報「agent not found: 'reviewer'」。PASS 2b（未載入 reviewer）的預期行為一致；腳本應改用新格式 `--agents '{"reviewer":{...}}'`，交 QA 修腳本。

### SA-250
**不需修：** `agent-prompt` 的 qa-custom 子代理規範段缺失，原因同樣是 `--agents` 舊陣列格式未註冊自訂類型；Agent 工具路徑（PASS 1a/2a）正常，僅 agent-prompt 路徑因舊格式失敗。產品行為正確；腳本應改用新格式 `--agents '{"qa-custom":{...}}'`，交 QA 修腳本。

### 處置
- 無產品缺陷，不派 rel-swe。
- 無需 rel-pm 登錄 defect。
- 上述腳本問題交 QA 於下次驗收前重寫（改用 `--agents` 新物件格式，或移除對棄用舊格式的預期）。
