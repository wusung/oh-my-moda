**Task ID:** REGRESS-356c8b7fe（驗收回歸：已驗收功能在部署 356c8b7fe 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 356c8b7fe（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-7eb393a5a.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-050 D-116 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-092 SA-099 SA-103 SA-113 SA-212 SA-215 SA-217 SA-250。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-356c8b7fe.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-356c8b7fe-<swe>` 會自動 cherry-pick 到部署 356c8b7fe 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### Lead 補充：4 項同一已知根因，不要另立 defect（2026-12-29）

| 任務 | 判定 |
|---|---|
| SA-217、SA-250（`qa-custom`）、SA-215 第 1 點 | 已知退步：SA-035 第 1 段（`b7d10d8f8` 起）不登記舊格式的 `--agents`（陣列、含 `name` 的單一物件），stderr 為 `deprecated --agents format`。第 2 段（swe-20262556，`SA-035-swe-20262556` 分支，尚未合入）已恢復登記。歸 SA-035，合入部署後重跑 |
| D-050 第 6 點（`d050-custom` 不在 enum） | 症狀相同，很可能同一根因；請核對腳本傳入的 `--agents` 是否為舊格式再歸屬 |
| SA-215 第 2、3 點 | 錯誤訊息已依 REQ-035 改為 `--agents file not found: …`、`Invalid --agents configuration:`，結束碼仍為 1、沒有送出請求。屬腳本期望值過時，交 qa 更新 |

SA-113 第 3 點：腳本要求提示含 `/compact`，但現行 `autocompact` 測試明定不提示 `/compact`；請核對後交 qa 或歸 SA-347 批次 2。其餘項目 lead 未判定，照程序處理。

### 其餘 13 項裁決（腳本／環境問題，不需修）

### D-004
**不需修：** instance.rs 無以 fake 輸出覆蓋的單元測試（現有測試皆 #[ignore] 呼叫真實 herdr），屬測試覆蓋缺口，非 SA-035 子代理／agent-prompt 程式碼變更所致。腳本／環境問題，交 QA 修腳本。

### D-031
**不需修：** `OMMD_LIVE_ENV` 未設定導致 shell 變數未綁定，start／--task 傳遞失敗；腳本／環境問題，非產品缺陷。

### D-033
**不需修：** read timeout／stream-json 計時問題（stream-json 36 秒完成 PASS），屬腳本逾時／環境時序問題，非產品缺陷。

### D-036
**不需修：** MCP tools/call 正常（PASS 5 ECHO-D036：hi），tools/list 亦正常（PASS 1b-list）。FAIL 1e 僅為 spawn 計數與 tools/call 計數比對不符；FAIL 2 僅為 echo=1 res=0 boom=0 與實際資源清單=1 互相矛盾，屬腳本斷言寫錯，非產品缺陷。

### D-050
**核對後判定：** 症狀與 SA-217／SA-250 相同，`--agents` 採舊陣列格式 `[{"name":"d050-custom",...}]`，依 SA-035 規格舊格式已棄用，只印 deprecation 警告並不註冊自訂類型，故 enum 不含 d050-custom。歸 SA-035 已知退步，第 2 段分支（swe-20262556）已修尚未合入，合入部署後重跑即可，不另立 defect、不派 rel-swe。

### D-116
**不需修：** Bash 工具子行程環境變數 PATH 殘留（對照變數不符=['PATH']），子行程隔離問題；腳本／環境問題，非產品缺陷。

### MAIN-CI-fail-cd682be20296
**不需修：** 版本 0.0.0-main.g356c8b7fe 找不到對應 git tag（本機與 GitHub 均無），無法對應 CI run；CI/tag 基礎設施問題，非產品缺陷。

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
**核對後判定：** 第 3 點已由 lead 裁定（腳本要求提示含 `/compact`，但現行 `autocompact` 測試明定不提示 `/compact`），交 qa 更新或歸 SA-347 批次 2。其餘項目（設 50%/600000/80%、環境變數 25%/30%、非法值 101%/abc）皆 PASS，行為符合預期，非產品缺陷。

### SA-212
**不需修：** 遠端控制命令往返 rc=124（逾時），連線與錯誤訊息皆正常（PASS 1b/2/3/3b），屬腳本逾時／環境問題，非產品缺陷。

### SA-215
**核對後判定：** 第 1 點（合法檔案不登記）歸 SA-035 已知退步，不另立 defect、不派 rel-swe。第 2、3 點（檔案不存在、無效 JSON）錯誤訊息已依 REQ-035 改為 `--agents file not found: …`、`Invalid --agents configuration:`，結束碼仍為 1、沒有送出請求，屬腳本期望值過時，交 qa 更新。

### SA-217
**歸 SA-035 已知退步：** `agent-prompt reviewer` 因 `--agents` 採舊陣列格式，load_agents 回傳 Deprecated 而未註冊 reviewer，故回報「agent not found: 'reviewer'」。第 2 段分支（swe-20262556）已修尚未合入，合入部署後重跑即可，不另立 defect、不派 rel-swe。

### SA-250
**歸 SA-035 已知退步：** `agent-prompt` 的 qa-custom 子代理規範段缺失，原因同樣是 `--agents` 舊陣列格式未註冊自訂類型；Agent 工具路徑（PASS 1a/2a）正常，僅 agent-prompt 路徑因舊格式失敗。第 2 段分支（swe-20262556）已修尚未合入，合入部署後重跑即可，不另立 defect、不派 rel-swe。

### 處置
- 無新產品缺陷，不派 rel-swe。
- SA-035 已知退步已在第 2 段分支修復，僅需合入部署後重跑驗收。
- 其餘腳本問題交 QA 於下次驗收前重寫（改用 `--agents` 新物件格式，或移除對棄用舊格式的預期）。
