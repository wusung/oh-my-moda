**Task ID:** D-105、SA-210（v0.11.0-rc.1 人工補派驗收）
**From:** pm（wD:pW）
**To:** qa（由 lead 安排開啟；qa 分頁一次只有一個，與推進器自動派的批次錯開）
**Background:** v0.11.0-rc.1（37f7cf48f）已於 2026-12-24 18:13 部署到 `/home/ubuntu/.cargo/bin/ommd`。這兩項推進器不會自動派：

- D-105：`deploy_contains.py` 回報缺少 a7b764591（PR #566）。那是 D-125 刻意撤回的舊做法，**不是漏帶**；重做的 PR #655（a9d94c61e）已在 rc.1。不要因此把 D-105 改回 In Progress。
- SA-210：已在 v0.10.0-rc.5 驗收通過，狀態維持 Done。本次只確認 v0.11.0 的後續修改沒有造成退步。

**Scope:** 只驗收，不改產品程式、不改 backlog。

## 驗收項目

| # | 任務 | 條件 | 做法與預期 |
|---|---|---|---|
| 1 | D-105 | REQ-180 的 AC-180-11～16、AC-180-18～21 | 逐條照 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-*.md 原文，用本機 stub 判定請求次數、動作是否執行、結束碼與訊息 |
| 2 | D-105 | 真實模型量測 | auto 模式、moda 端點，至少 20 個動作，涵蓋 Read、Write、Edit、Bash。記錄允許、拒絕、空白回應、重問的次數。空白回應兩次而放行＝FAIL |
| 3 | SA-210 | `SA-210.sh`、`SA-210-turn.sh` 全部既有項目 | #12 左右鍵預期 FAIL，歸 SA-303；其他不得 FAIL |
| 4 | SA-210 | 補測 `--resume` 的 token 數 | 恢復會話後第一個回合，進度列的 token 數只算該回合，不沿用上一個會話的數字 |
| 5 | D-093（2026-12-24 追加；誤報原因與 D-105 相同：#587 被還原，重做的 #591 在 rc.1） | REQ-125 的 AC-125-05，條文在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-125-*.md | 隔離 HOME 執行 `ommd plugin install <不存在的單段名稱>` → 訊息為 `Failed to install plugin "<名稱>": Plugin "<名稱>" not found in any configured marketplace.`，exit 1，`plugin list` 沒有該項。已註冊的 marketplace 有該名稱時 → 找得到。驗收檔另寫 `docs/acceptance/D-093.md` |

## Constraints

- 照 /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md 的沙盒、隔離 HOME、腳本與提交規定。#1、#3、#4 用假金鑰與 127.0.0.1 端點；#2 以 `moda_env.py` 注入金鑰，不得讀取或印出。
- #2 的動作只能寫入自己的沙盒，不執行刪除沙盒以外路徑的命令。
- 互不相干的情境同時跑，但主機負載高時不加並行；時間類項目失敗時，在低負載單獨重跑一次，兩次結果都記錄。
- 發現產品缺陷只記錄，不修。

**Done when:** `docs/acceptance/D-105.md` 新增，`docs/acceptance/SA-210.md` 末尾追加 `## 重驗`（都在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/ 下），附真實輸出與執行檔 sha256；提交後通知 pm（wD:pW）。

## Reply
