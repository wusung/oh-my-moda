**Task ID:** REGRESS-37f7cf48f（驗收回歸：已驗收功能在部署 37f7cf48f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 37f7cf48f（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c840e208b.md 中為 PASS 或未列）：D-009 D-036 D-052 D-058 D-070 D-082 D-164 D-180 SA-008 SA-060-swe-ommd-verify-fail SA-090 SA-095 SA-103 SA-209-swe-ommd-edit-failure-defect SA-254。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-37f7cf48f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-37f7cf48f-<swe>` 會自動 cherry-pick 到部署 37f7cf48f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

### 裁決摘要（rel-triage，2026-12-24 20:0x）
- **產品回歸（需修）：1 項，D-036。** 派 rel-swe-20262395 定位與修正：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-rel-swe-20262395.md`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262395`，分支 `REGRESS-37f7cf48f-rel-swe-20262395`，tab `wD:p366`）。
- **腳本過時／預期行為變更（非產品回歸）：多數。** 交 qa 修腳本：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-qa-scripts.md`（tab `wD:p35V`）。
- **待 PM 裁決（需求行為）三項：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-pm-rulings.md`（pm `wD:pW`）。
- **不需 defect 登錄的理由**：下列「預期行為變更」都已有 PM 或規劃依據（D-065、D-135、D-172）；D-036 待 swe 定位後再決定是否登錄。

### 逐支判定（rc.1＝37f7cf48f，對照 rc.6＝c840e208b）

| 任務 | 判定 | 證據 | 處置 |
|---|---|---|---|
| D-058 | 腳本過時 | 預設工具集不含 `write`（SA-204，rc.6 亦同）。rc.6 通過是因權限閘訊息先出現；rc.1 依 D-065 先回 `No such tool available: Write`（`tool_error.rs:23`）。以 rc.1 重跑 16 項全 FAIL、同一訊息 | qa：加 `--tools` |
| SA-254 | 腳本過時 | 2c 同原因（write 未註冊；檔案未建） | qa |
| D-009 | 預期行為變更＋腳本 | 第 4 項 `echo hello-from-check` 為唯讀，D-172（`fdaff460c`，已於切分支前合入，隨 rc.1）免詢問 | qa 改非唯讀指令；deny 語意 PM Q1 |
| D-070 | 預期行為變更＋腳本 | 5a–5c、6b 的 `echo hello` 唯讀，D-172 不送分類器 | qa |
| D-082 | 預期行為變更＋腳本 | 第 3 項同 D-070 | qa |
| SA-209 | 預期行為變更＋腳本 | 測試檔 `.mcp.json` 在受保護清單（`permission/protected/names.rs`，D-135 `26dec70a7`；v0.11.0 規劃第 508 行列為行為變更）。rc.1 回 `writes to protected path … allow rules cannot approve this`（rc.1 重跑 3 組 FAIL） | qa 改用非受保護檔 |
| D-052 | 腳本缺陷 | 第 5 項：`QS` 把 TUI 重繪的同一行提示重複計入（`'a-yes','b-no','a-yes','b-no'`）。產品實際 asked=2、`~/.ommd.json` 與載入結果皆正確（rc.1 重跑 FAIL 原因僅此） | qa 去重 |
| D-036 | **產品疑點，需修** | 一次 session 內 server 收到 initialize、tools/list、resources/list、`tools/call(echo one)` 後無任何後續請求（`acc-D-036/a.log`）；resources/read 未發出；rc.6 為 PASS | rel-swe-20262395 定位（腳本或產品未定） |
| D-164 | 待 PM 裁決 | 第 3m 項（循環連結）互動模式直接拒絕、不詢問；腳本期待詢問（與 R1–R3 一致）。其餘 40 項 PASS，重跑結果相同 | PM Q2 |
| D-180 | 腳本擷取＋待 PM 裁決 | 6b–6e 未擷取到提示（None），6a 字串與 Rust 單元測試 `d180_prompt_spoof.rs:336` 格式一致；7e/7f auto 模式無提示，依 PM 2026-12-24 worktree 免權限更正（`44c38f65b`） | qa 查擷取；PM Q3 |
| SA-008 | 環境（需回歸包裝重跑） | 直接執行缺 moda 認證注入（`MODA-ENV WARN`，由 `moda_env.py` 注入）；原報告 TIMEOUT 301 秒，系統負載約 25–30 | qa 以包裝低負載重跑 |
| SA-090 | 環境／計時 | 直接執行缺 `OMMD_AUTH_TOKEN`（FAIL 3、4 為此）；原報告 `-p` exit 124 於高負載 | 同上 |
| SA-095 | 環境 | 1a／1b 需真實模型（直接執行回 `no API key`，rc=1）；AC-075-03 未確認 | 同上 |
| SA-103 | 環境 | 直接執行回 `no API key`（rc=1）；需真實模型與雲端會話 | 同上 |
| SA-060-swe-ommd-verify-fail | 模型依賴 | FAIL 4：模型未以字面 pattern 呼叫 Grep（真實模型） | 同上，重跑 |

### 判定要點
- **D-058 不是 Write 工具消失**：rc.6 的 init `tools` 清單同樣不含 `write`（已用 rc.6 `ommd.prev` 實跑對照）。差別只在失敗訊息的先後。
- **沒有需要 hold 或 revert 的任務**：產品回歸只有 D-036 一項，且尚未確認是產品。
- **不改 regress 報告**，本判定只記在本 Reply。
- 驗證用執行檔：`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1`（rc.1，sha256 4b326d26f6e7）、`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc6`（rc.6）。
- 本 triage 未讀取、未印出任何金鑰；環境類項目未以 moda 認證重跑（需回歸包裝）。
