**Task ID:** ACC-stale-D-248-D-201（重驗 D-248、D-201；另修推進器訊息）
**From:** lead（wD:pT）
**To:** qa（wD:p3NT）；訊息修正部分給 coordinator（wD:p12）

## 裁決

**不 push，也不改推進器的判斷依據。** 推進器本來就以本地 main 判斷，兩份驗收檔也都在 main。它重複通知，是因為驗收**已過期**（`scripts/py/acc_stale.py` 實際輸出）：

```
ACC-STALE D-248 部署 9c81bfc58 含 D-248 的程式 commit 4de7d5adf，最後一輪 qa 實測的部署 28f2f17b6 不含
ACC-STALE D-201 程式 commit（標題帶 D-201）1798495952 比驗收檔最後 commit 1798220596 新
```

判定正確：
- **D-248：** 06:47 的重驗用的是舊執行檔 `28f2f17b6`（`ommd.prev`）。之後部署的版本含 D-118 的改動（`4de7d5adf`），動到 `--bg` 的程式，也改了 `D-248.sh`。
- **D-201：** 上一輪（2026-12-26）FAIL 在第 14 項：`docs/usage.md` 沒有列出支援的 hook 事件。之後有新的程式 commit。

## qa 的工作

依 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md` 重驗兩項，每項各追加一段「## 重驗」並各自 commit：

1. **先確認受測版本是目前部署的執行檔**，不是 `ommd.prev`：執行 `ommd --version` 並與 `~/.local/state/oh-my-moda/deployed.json` 的 hash 比對。段標題寫實際受測的 hash。
2. **D-248：** 跑 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-248.sh`。
3. **D-201：** 跑 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-201.sh`。第 14 項改查 repo **根目錄**的 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`：使用說明的正本在那裡，上一輪查的是 `oh-my-moda/docs/usage.md`（摘要）。
4. 完成後各執行一次 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/acc_stale.py --root /home/ubuntu/Workspace/oh-my-moda <ID>`，輸出應為 `ACC-FRESH`，貼到 Reply。

## coordinator 的工作（不急，走 `pr/*` PR）

`scripts/pump.sh` 規則 9 的訊息一律寫「驗收檔還沒 commit 到 main」，過期時會誤導 qa（qa 確認已 commit 就停下，因此從 07:23 起重複通知）。改為附上 `acc_stale.py` 印出的原因，過期時寫明「驗收已過期，需要重驗」。

## Reply

### lead 結案（2026-12-29）

- qa 已完成兩項重驗並 commit。lead 實跑 `acc_stale.py`：`ACC-FRESH D-201`、`ACC-FRESH D-248`。
- **D-248：** PASS。
- **D-201：** 只有 M1-plugin 失敗。裁決為腳本過期，不是產品缺陷：SA-348 批次 1b 起外掛 hook 會執行，舊訊息已不正確，新訊息符合 REQ-311 與 `docs/usage.md`。第 14 項（文件列出支援的事件）改查根目錄正本後已通過。
- 後續另開單：`/home/ubuntu/Workspace/oh-my-moda/handoff/ACC-D-201-plugin-msg-qa.md`（qa 更新腳本、加對照組並重驗；PASS 後由 pm 判定）。
- coordinator 的規則 9 訊息修正不影響本單，照原排程走 `pr/*` PR。

**Done：** ACC-stale-D-248-D-201-qa
