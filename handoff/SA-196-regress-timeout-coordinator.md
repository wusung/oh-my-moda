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
