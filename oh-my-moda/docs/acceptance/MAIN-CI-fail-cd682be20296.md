# 驗收實測 MAIN-CI-fail-cd682be20296（REQ：無，Source=defect（CI 設定）；條件取自 docs/requirements/backlog.md 該列「驗收：rc 的 CI run deps job success 即可，不需 qa 黑箱」與 handoff/RC8-accept-qa.md 第 5 項；部署 ommd @ 00525cb26（v0.8.0-rc.8）；qa 實測 2026-12-20 11:05；腳本 oh-my-moda/tests/acceptance/MAIN-CI-fail-cd682be20296.sh）

不執行 ommd（依交接單）。沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-110304（main @ 676d56cb8）。腳本以 `gh run view` 取 release/v0.8.0 @ 00525cb26 的 CI run 50572549295，另以 `git show 00525cb26:oh-my-moda/deny.toml` 核對修正內容。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | CI run 對應 release/v0.8.0 @ 部署版 00525cb26 | `gh run view 50572549295 --repo wusung/oh-my-moda --json headSha,headBranch,status,conclusion,workflowName` | `{"conclusion":"success","headBranch":"release/v0.8.0","headSha":"00525cb26f0000590d388f20580cd3e930fbe252","status":"completed","workflowName":"ci"}` | ✅ |
| 2 | rc 的 CI run deps job success | `gh run view 50572549295 --repo wusung/oh-my-moda --json jobs --jq '.jobs[] \| select(.name\|test("deps")) \| {name,conclusion}'` | `{"conclusion":"success","name":"deps"}` | ✅ |
| 3 | deps job 的 `cargo-deny check licenses bans` 通過 | `gh run view --repo wusung/oh-my-moda --job 156047673197 --log` | `bans ok, licenses ok` | ✅ |
| 4 | 修正內容進入部署 commit：deny.toml 允許 MIT-0、oh-my-moda-mcp 有授權宣告 | `git show 00525cb26:oh-my-moda/deny.toml` | 第 32 行 `"MIT-0",  # borrow-or-share…`；`[[licenses.clarify]] crate = "oh-my-moda-mcp" expression = "MIT"` | ✅ |

## 不符合與疑點
- 對照：rc.7 run 50567364237（82b21a054）deps=`failure`；rc.8 run 50572549295 deps=`success`，修正生效。
- 同 run 全部 job：`changes=success fmt=success windows-build=success lint=success build-test=success scripts-e2e=success deps=success release-bin=success`。
- 腳本 #3 會下載 job log，需 gh 已登入；回歸環境無 gh 時 #1～#3 會 FAIL（屬環境，非本項缺陷）。
- 交接單要求末行寫 `ACCEPTANCE PASS`，與常設程序 handoff/ACCEPT-procedure-qa.md AC 3（qa 不得寫 ACCEPTANCE 行，由 PM 判定後補）衝突；依常設程序與 rc.7 先例寫 `QA 實測：` 行。

QA 實測：PASS（待 PM 判定）

## PM 判定（2026-12-20 11:40）
- 核對結果：腳本 main:oh-my-moda/tests/acceptance/MAIN-CI-fail-cd682be20296.sh 存在。PM 自行重跑 gh run view 50572549295：headSha 00525cb26f00…（＝deployed.json rc.8）、headBranch release/v0.8.0、conclusion success、deps job success；git show 00525cb26:oh-my-moda/deny.toml 第 32 行含 MIT-0、第 58～59 行 oh-my-moda-mcp clarify MIT。修正經 D-036 backport c0f53ee95 進 rc.8，與 backlog 驗收條件「rc 的 CI run deps job success」相符。rc.7 對照 run 50567364237 deps failure，修正生效。腳本 #1～#3 依賴 gh 登入，屬環境前提，非缺陷。

ACCEPTANCE PASS

## PM 判定（2026-12-23，v0.9.0-rc.9，b192613bb）

- 回歸的 4 PASS 不採計：腳本查的是寫死的 v0.8.0-rc.8 CI run，不能證明本版。
- PM 改查 rc.9 的 CI run 51169672095（headSha b192613bb，release/v0.9.0）：`deps` job success（job 158036246907）；該版 `deny.toml` 含 `MIT-0` 與 `oh-my-moda-mcp` 的授權宣告。
- 該 run 整體為 failure，只有 `scripts-e2e` 一個 job 失敗，與本項的授權檢查無關。
- 請 qa 下次更新腳本時，改用受測版本對應的 CI run。

ACCEPTANCE PASS
