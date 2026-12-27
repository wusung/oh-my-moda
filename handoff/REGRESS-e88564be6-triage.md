**Task ID:** REGRESS-e88564be6（驗收回歸：已驗收功能在部署 e88564be6 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 e88564be6（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-4a717b12c.md 中為 PASS 或未列）：BOOT-3 D-004 D-027 D-031 D-033 D-036 D-071 D-079 D-086 D-100 D-101 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-077 SA-092 SA-099 SA-103 SA-113 SA-212。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e88564be6.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-e88564be6-<swe>` 會自動 cherry-pick 到部署 e88564be6 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### BOOT-3 — **不需修：** NIM 端點 HTTP 429 限流，重試後被系統中斷（Interrupted · by system (shutdown)），rc=124。非產品缺陷，屬端點環境問題。

### D-004 — **不需修：** fake herdr 單元測試覆蓋缺口（現有測試皆 #[ignore]，呼叫真實 herdr），cargo-gate 擋 cargo test --workspace。非產品缺陷，Lead 評估後續修復。

### D-027 — **不需修：** NIM 端點 HTTP 429 限流，重試後被系統中斷，rc=124（FAIL 5f）。非產品缺陷，屬端點環境問題。

### D-031 — **不需修：** 腳本環境變數 OMMD_LIVE_ENV 未設定（`_ : line 4: OMMD_LIVE_ENV: unbound variable`），導致 start 組參數與 --task 傳遞失敗。非產品缺陷，屬測試環境問題。

### D-033 — 產品缺陷（已派，參考既有 handoff）
client_timeout 邏輯損壞：read_timeout=5s 未生效，critique 耗時 0s 立即返回而非等待 35s；print rc=1 16s（read timeout）但 critique rc=0 0s。已派 rel-swe-D-033（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-4a717b12c-rel-swe-D-033.md），不在本輪 REL_CAP 內重複派工。

### D-036 — **不需修（待重跑）：** NIM 端點 HTTP 429 重試後被系統中斷，rc=124（FAIL 1c MCP server 交握逾時、Interrupted by system）。需設 OMMD_MODEL=moda 後重跑，才能判定 MCP 逾時是否為產品缺陷。暫不派工。

### D-071 — 產品缺陷（REL_CAP 排隊中）
舊格式且 exe 相符的會話未被終止（FAIL 4b：old format session 與 sleep 程序皆未收到終止訊號）。產品缺陷，本輪 REL_CAP=2 已由 D-086、D-122 佔滿，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-rel-swe-D-071.md，待名額釋出後派工。

### D-079 — 產品缺陷（REL_CAP 排隊中）
MCP 伺服器核准狀態未正確追蹤：list 顯示「Pending approval」但 session 標記 proj=無、user=有不符；tool_result 回傳 mcp 工具不可用（FAIL 7g）。產品缺陷，本輪 REL_CAP=2 已由 D-086、D-122 佔滿，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-rel-swe-D-079.md，待名額釋出後派工。

### D-086 — 產品缺陷（已派 rel-swe-D-086）
enabledMcpjsonServers 設定未生效：~/.ommd.json projects.<cwd> enabledMcpjsonServers 設定後，該會話與下一個 -p 會話皆不載入 MCP 伺服器（FAIL 2a 已執行=True 但實際未載入；FAIL 3c 回答 y 後載入為 []，下一個 -p 會話亦為 []）。交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-rel-swe-D-086.md。

### D-100 — 產品缺陷（REL_CAP 排隊中）
managed 層僅給 api_key 未給 endpoint 時，仍嘗試連線而不退回 file 端點（FAIL f1a–f1d：連線目標皆為「無連線：connection error · retrying」，不得連 file 端點＝stub）。產品缺陷，本輪 REL_CAP=2 已由 D-086、D-122 佔滿，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-rel-swe-D-100.md，待名額釋出後派工。

### D-101 — 產品缺陷（REL_CAP 排隊中）
safe mode 與 --plugin-dir 併用時 exit=124（超時），與基準 exit=0 不符（FAIL 4）。產品缺陷，本輪 REL_CAP=2 已由 D-086、D-122 佔滿，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-rel-swe-D-101.md，待名額釋出後派工。

### D-116 — 產品缺陷（已派，參考既有 handoff）
D-113（PR #644）加入 OMMD_TRUST_WORKSPACE 到 SENSITIVE_ENV_VARS（9→10 項），但 cli/tests/d116_subprocess_env.rs KEYS 清單仍為 9 項，要求與產品清單完全相等，合併後測試必失敗。已派 rel-swe-D-116（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-D-116.md），不在本輪 REL_CAP 內重複派工。

### D-122 — 產品缺陷（已派 rel-swe-D-122）
sessionRecap/session history 從第 2 訊息起記錄不符：stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", …]，預設/on/off 及 split/chunk/chars/slow 全部組合失敗（FAIL 1-*）；第 4 行 /config 輸出被歷史記錄遺漏（FAIL 2-*）。交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-rel-swe-D-122.md。

### D-123 — **不需修：** 版本號 0.0.0-main.ge88564be6 不是 X.Y.Z 或 X.Y.Z-rc.N 格式，腳本拋出 ValueError 無法推算 AC-072-07 情境（FAIL 例外-ac07a/ac07b）。版本流程已取消（2026-12-28），非產品缺陷。

### MAIN-CI-fail-cd682be20296 — **不需修：** 版本 0.0.0-main.ge88564be6 找不到對應 tag v0.0.0-main.ge88564be6（本機與 GitHub 都沒有），無法對應 CI run。版本流程已取消，不打 tag，非產品缺陷。

### SA-008 — **不需修（待重跑）：** NIM 端點超時（rc=124），PASS 4 後 Terminated。需設 OMMD_MODEL 後重跑才能判定。暫不派工。

### SA-013 — 產品缺陷（已派，參考既有 handoff）
loop_rs 進度追蹤：第三次相同工具呼叫執行 1 次而非 0 次（FAIL 2：rc=2 bash=未執行，工具允許清單為空）。已派 rel-swe-SA-013（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-SA-013.md），不在本輪 REL_CAP 內重複派工。

### SA-058 — **不需修：** 腳本預期過期：PM 2026-12-20 裁決 --chrome/--no-chrome 不生效；--bare --max-tokens 77 與基準差異=['max_tokens', 'system', 'tools']。非產品缺陷。

### SA-077 — **不需修：** NIM 端點超時（rc=124，Interrupted · by system (shutdown)），--interactive 未進入互動提示符（FAIL AC-020-01/02）。非產品缺陷，屬端點環境問題。

### SA-092 — **不需修：** 版本號 0.0.0-main.ge88564be6 不是 X.Y.Z 或 X.Y.Z-rc.N 格式，腳本拋出 ValueError（FAIL 例外-ac07a/ac07b）。版本流程已取消，非產品缺陷。

### SA-099 — **不需修：** 腳本預期過期（--bare / D-204 相關變更，context all 預期條目數與實際不符）。非產品缺陷。

### SA-103 — **不需修：** 設 autocompact 0 後未顯示 /compact 提示，實際顯示 /autocompact 提示（FAIL 3）。D-204 已將 /compact 改為 /autocompact，腳本預期未隨更新。非產品缺陷。

### SA-113 — **不需修：** 設 autocompact 0 後未顯示 /compact 提示，實際顯示 /autocompact 提示（FAIL 3）。D-204 已將 /compact 改為 /autocompact，腳本預期未隨更新。非產品缺陷。

### SA-212 — **不需修：** 遠端控制命令往返失敗（rc=124，FAIL 4），NIM 端點限流/超時。非產品缺陷，屬端點環境問題。
