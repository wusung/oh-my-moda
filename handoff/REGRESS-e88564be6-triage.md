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

### D-071 — **不需修：** lead 2026-12-28 重現後更正，非產品缺陷。D-187 起 ommd 為 non-dumpable，腳本用新版行程模擬舊紀錄，讀不到 exe；這個情境實際不存在（見 `commands/background/identity.rs` 開頭說明）。略過該設定後 11/11 PASS。腳本修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。

### D-079 — **不需修：** lead 2026-12-28 重現後更正，非產品缺陷。與 D-086 同一原因。只修版號判斷後 20/20 PASS。腳本修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。

### D-086 — **不需修：** lead 2026-12-28 重現後更正，非產品缺陷。main 版號改為 `0.0.0-main.g<hash>`，腳本誤判為舊版而呼叫已不存在的 `mcp` 工具。只修版號判斷後 16/16 PASS，`.mcp.json` 核准正常。腳本修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。

### D-100 — **不需修：** lead 2026-12-28 重現後更正，非產品缺陷。D-187 起 strace 讀不到連線位址，腳本誤判為無連線。略過該設定後 22/22 PASS，沒有連到 file 端點。腳本修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。

### D-101 — **不需修：** lead 2026-12-28 重現後更正，非產品缺陷。真實模型端點逾時（rc=124）。改用本機 stub 後 5/5 PASS。腳本修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。

### D-116 — 產品缺陷（已派，參考既有 handoff）
D-113（PR #644）加入 OMMD_TRUST_WORKSPACE 到 SENSITIVE_ENV_VARS（9→10 項），但 cli/tests/d116_subprocess_env.rs KEYS 清單仍為 9 項，要求與產品清單完全相等，合併後測試必失敗。已派 rel-swe-D-116（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-D-116.md），不在本輪 REL_CAP 內重複派工。

### D-122 — **不需修：** lead 2026-12-28 重現後更正，非產品缺陷。main 版號改為 `0.0.0-main.g<hash>`，腳本誤用舊的歷史格式比對。6 行輸入 stub 全部收到，沒有遺失；只修版號判斷後 12/12 PASS。腳本修正單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。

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
