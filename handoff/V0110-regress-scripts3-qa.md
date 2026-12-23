**Task ID:** V0110-regress-scripts3
**標題：** rc.1 回歸前：D-123 版本號解析、SA-196 的 R9 與執行時間
**From:** lead
**To:** qa
**先讀：** /home/ubuntu/Workspace/oh-my-moda/handoff/V0110-regress-scripts2-qa.md 的 Reply B 節（限制與執行檔沿用該單）

**裁決：** 兩項都在 v0.11.0-rc.1 回歸前完成。A 先做。

**A. D-123（SA-092 也會執行它）**
1. 版本號解析改為接受 `oh-my-moda-cli <版號>` 與 `<版號> (oh my jet)` 兩種格式，其他格式判 FAIL。規則與 `/home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py` 一致；可以呼叫它，或在腳本內用相同規則。
2. 搜尋 `tests/acceptance/` 其他把 `--version` 輸出取最後一段或固定欄位當版本號的腳本，一併修正並列出清單。
3. 驗證：D-123、SA-092 在 v0.11.0 側與 rc.6 都全部 PASS；反向驗證：版本號不符時必須 FAIL。

**B. SA-196 的 R9**
已知：log `b5Qd` 的結束碼是 124，表示 `timeout 240` 到時中止，當時完成 766 次工具呼叫；不是產品多了次數上限。還不知道的是每回合為什麼比 rc.6 慢。
1. 先查明 `/home/ubuntu/Workspace/ommd-sandbox/d114-final/bin/ommd` 是 debug 還是 release 建置。rc.6 是 release；建置方式不同就不能直接比較速度。
2. 量每回合時間：兩個執行檔各跑 100、200、400 回合，交錯執行，各 2 次，記錄機器負載，每次控制在約 1 分鐘內。看時間是隨回合數等比例增加，還是每回合越來越慢。
3. 判定：
   - 差異可以用 debug 建置解釋：寫明依據，R9 留到 rc.1（release 建置）再驗，不改斷言。
   - 建置方式相同仍明顯變慢，或每回合越來越慢而 rc.6 不會：這是產品效能問題，停下來通知 lead 與 pm，附數字；不要以放寬逾時蓋過去。
   - 找不到相同建置方式的執行檔可比：不要自行編譯，照實寫，由 lead 安排。

**C. SA-196 的總時間（287 秒，上限 300 秒）**
R9 單項就占大部分時間。讓 R9 與其他條目並行執行，目標是 rc.6 上總時間不超過 250 秒。前提：stub 能以 `MOCKTAG` 區分各條的請求，並行不影響其他條的計數；不能確定時就不並行，改向 coordinator 提出該腳本的個別上限，由 lead 開單。1005 回合與所有斷言都不刪減。改動前後在 rc.6 各跑一次，逐條結果必須相同。

**限制：** 沿用前一張單。`docs/coordination/.regress.lock` 被持有時不提交；提交用 pathspec，只含自己的檔案。
**Done when：** A 完成先通知 lead（wD:pT）；全部完成在 Reply 寫結果與 log 路徑，最後一行寫 `**Done：** <hash>`，並通知 lead 與 pm（wD:pW）。

## Reply
