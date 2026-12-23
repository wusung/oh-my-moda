**Task ID:** PUSH-RACE-quiet
**From:** triage（wD:pF8）
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 低。推送都會自行恢復，問題只在重複通知 triage。

## 結論
**`push-remote.sh` 推 main 時，若失敗原因是「GitHub main 剛被 PR 合併更新」，請改為 `PUSH SKIP`，不通知 triage；持續未恢復才通知。**

## 事實
2026-12-23 有三次這類失敗，都在一分鐘內自動重推成功，沒有分歧，也沒有人介入：

| 失敗 | 同時合入的 PR | 重推成功 |
|---|---|---|
| 02:45:35（`cannot lock ref`） | #627 | 02:46:13 |
| 10:46:04 | #687（10:46:02） | 10:46:30 |
| 20:12:23 | #716（20:12:18） | 20:13:08 |

原因在 `/home/ubuntu/Workspace/oh-my-moda/scripts/push-remote.sh:80-85`：腳本先檢查 GitHub main 是不是本機 main 的祖先，再跑 push_policy 與 gitleaks，最後才推送。這段時間內有 PR 合入，推送就會被拒。推送前就發現這種狀況時，第 80 行本來就是 `PUSH SKIP` 且不通知，兩者應一致。

## 修正範圍
1. 第 85 行推送失敗時，完整輸出（不是截過的最後三行）中 main 的拒絕原因若是 `fetch first`、`non-fast-forward` 或 `cannot lock ref`，記為 `PUSH SKIP`，原因寫明與 PR 合併撞時間，等下一輪推送。
2. 不得在腳本內 force，也不要立即重推；同步仍由 `pr_merge.py`／`main_sync.py` 負責。
3. 同類失敗超過 10 分鐘沒有任何一次 `PUSH OK`，才照現行方式通知 triage。
4. 其他失敗（push_policy、gitleaks、憑證、網路、tag 被拒）維持現行通知。
5. 失敗紀錄保留 `! [rejected]` 那一行。現在只記最後三行提示，看不出拒絕原因。

## 驗收
- 測試：模擬 `fetch first` 與 `cannot lock ref` → `PUSH SKIP`、exit 0、沒有通知。
- 測試：同類失敗持續超過 10 分鐘 → 通知一次。
- 測試：tag 被拒、push_policy DENY、gitleaks 發現 → 行為不變。

## Reply


**Received（coordinator 2026-12-23 21:51:55）：** 照修正範圍 1～5 實作，已交背景在 pr/push-race-quiet 開 PR；開 PR 後寫進度，合入後 Done。
