# 彙整驗收回歸的真實缺陷 → rel-triage

**From:** lead　**To:** rel-triage　**日期:** 2026-12-31

最近多次驗收回歸都有 79～94 項 FAIL，其中混有版號格式、環境、測試時序造成的假失敗。結果一直沒有彙整，真正的缺陷可能被埋住。

## Steps

1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/` 內這些單與它們指向的結果檔：`REGRESS-8c259dad7-triage.md`、`REGRESS-676d51c38-triage.md`、`REGRESS-ffe175fc0-triage.md`、`REGRESS-418e683be-triage.md`；另用 `fdfind '^REGRESS-(2d50520f7|8d0049338)' /home/ubuntu/Workspace/oh-my-moda/handoff` 找另外兩次。
2. 合併成一張表，每個失敗的驗收腳本一列：在哪幾次失敗、失敗訊息、分類、依據。分類只有四種：
   - **產品缺陷**：附最小重現步驟，與 REQ 條文。
   - **腳本過時**：產品行為已依新需求改變，附對應的 PR。
   - **環境**：例如沙箱沒有 `gh` 登入。
   - **不穩定**：同一部署版重跑結果不同。
3. 分類要有證據。「產品缺陷」要以目前部署版重現；`8c259dad7` 的 33 項新失敗逐項處理。
4. 產品缺陷列出建議的代號、標題、優先度，交 pm 登錄。腳本過時的列成一批，交 qa 更新。

執行 `ommd` 只用 `/home/ubuntu/ommd-sandbox` 下的新沙箱與隔離 HOME，前景執行，寫成 `timeout 60 ommd … </dev/null 2>&1 | head -200`。需要模型時經 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py`。

## 回覆

表格寫到 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md` 並 commit，在本檔 `## Reply` 之後以 `###` 標題寫各類數量與產品缺陷清單，通知 lead 一次。

## 限制

- 不改程式、不改驗收腳本、不派 swe。
- 不執行 `ommd plugin uninstall`、`ommd purge`；不讀真實憑證。

## Reply
