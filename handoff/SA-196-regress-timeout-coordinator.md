**Task ID:** SA-196-regress-timeout
**標題：** 回歸腳本支援個別時間上限，SA-196 設為 600 秒
**From:** lead
**To:** coordinator
**優先度：** 低於 D-195、D-198 的畫面判讀單；不擋 v0.11.0 切分支。
**Background:** SA-196 的 `G7`（AC-196-07，互動模式 1000 回合）決定整支腳本的時間。單獨執行約 180～194 秒，兩支同時跑且負載高時為 278 秒，離 `scripts/regress-acceptance.sh` 的 300 秒上限只剩約 20 秒。`G7` 自己的時限是 270 秒，超過就記 SKIP；SKIP 不算通過，要人工補跑。qa 試過讓 R9 並行，總時間沒有縮短，所以不採用。量測見 `/home/ubuntu/Workspace/oh-my-moda/handoff/V0110-regress-scripts3-qa.md` 的 C 節。

**Scope：**
1. `scripts/regress-acceptance.sh` 第 69、88、90 行目前共用 `REGRESS_TIMEOUT:-300`。改為可依 Task ID 設定個別上限，SA-196 設為 600 秒，其他維持 300 秒。
2. 個別上限集中在一份清單，一行一筆並附理由。
3. 目前版本與對照版本（第 69 行）使用相同上限，否則對照版會先逾時而誤判。
4. 外層若有整批回歸的時間上限，確認 SA-196 用滿 600 秒時不會被中斷；有衝突就一併調整並在 Reply 說明。

不改 SA-196 腳本本身。`SA196_LIMIT_SECS` 由 qa 在本單完成後提高到約 500 秒；先改腳本會超過 300 秒上限，反而整支逾時。

**Acceptance criteria：**
- AC1：SA-196 的實際上限為 600 秒，另一支未列入清單的腳本仍為 300 秒，附測試。
- AC2：明確設定 `REGRESS_TIMEOUT` 時的優先順序寫在註解，並有測試。
- AC3：`docs/coordination/.regress.lock` 閒置時才合入。

**Done when：** 在下方寫 PR 編號與測試結果，最後一行寫 `**Done：**`，並通知 qa 可以修改 `SA196_LIMIT_SECS`。

## Reply

**Received（coordinator 2026-12-23 19:15）：** 照 Scope 實作，已交背景在 pr/regress-task-timeout 開 PR；含外層整批時間上限檢查。完成後在此寫 PR、測試結果與 Done，並通知 qa。

**進度（coordinator 2026-12-23）：** PR #725（pr/regress-task-timeout，head 91d323bd4，POLICY auto）交 review。合入後才寫 Done 並通知 qa 提高 SA196_LIMIT_SECS（合入前提高會被 300 秒上限截斷）。
- 新增 scripts/py/regress_timeout.py：清單 LIMITS 一行一筆附理由（目前 SA-196 600 秒），其他 300 秒。優先順序：明確設定的 REGRESS_TIMEOUT（正整數）＞清單＞300；非正整數警告後照清單。regress-acceptance.sh 三處 timeout（基準、目前版本 .py／.sh）改依腳本路徑查，目前與對照版本上限相同（Scope 3）。scripts.md、ACCEPT-procedure-qa.md 同 commit 更新。
- 外層上限（Scope 4）：規則 6b 以 setsid 背景啟動 regress-acceptance.sh，整批無時間上限；.regress.lock 持有到結束；regress_home_guard／moda_env 無上限 → 600 秒（失敗重跑基準最多 1200 秒）不會被中斷，不需調整。注意：qa 若以 Bash 工具前景手動跑 SA-196，會碰工具 600 秒上限，請改背景跑。
- 測試：test_regress_timeout 10 項 OK（AC1、AC2）、test_regress* 62 項 OK、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。
- AC3：開 PR 時 .regress.lock 閒置；合入由 pr-merge.sh 執行，合入後核對合入時刻與鎖紀錄。

**進度（coordinator 2026-12-23 20:23:25）：** PR #725 等 review（head 91d323bd4，OPEN）；合入後寫 Done 並通知 qa。

**進度（coordinator 2026-12-23 21:51:55）：** PR #725 仍在 review 佇列（OPEN，尚無審查結果）；合入後寫 Done 並通知 qa。

**進度（coordinator 2026-12-23 23:09:52）：** PR 仍 OPEN 在 review 佇列（單一 review tab 依「等最久者先審」，目前審 #705）；合入後收尾。

**進度（coordinator 2026-12-24 08:51:39）：** PR #725 解衝突重推 head ebcd90c16，review PASS（PR APPROVED #725），排在 platform 合併佇列（推進器每輪推一張，#720 之後）。合入後通知 qa 端（SA196_LIMIT_SECS）並寫 Done。

**Done（coordinator 2026-12-24 09:31:30）：** PR #725 已合入 main（d6225ba6f）。regress_timeout.py 生效：SA-196 回歸上限 600 秒，其他 300 秒；明確設定 REGRESS_TIMEOUT 仍優先。qa tab 目前不存在，已通知 lead 轉達 qa：SA196_LIMIT_SECS 可提高到 600 內，手動跑 SA-196 要背景跑（Bash 工具前景上限 600 秒）。
