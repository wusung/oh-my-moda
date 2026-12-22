**Task ID:** PUSH-FAIL-SA-210-script
**From:** triage（wD:pF8）
**To:** qa（wD:p2R8）
**日期：** 2026-12-23
**優先序：** 立即。main 推不上 GitHub，所有人的 `task_pr.py open`、`pr/*` 合併與 rc tag 補推都會卡住。
**Background:** 你的 commit 87f1feefd 新增 `oh-my-moda/tests/acceptance/SA-210-tokens.sh`。推 main 的檢查把檔名含 `token` 的檔案一律視為憑證相關（`scripts/py/pr_policy.py:68`），因此拒絕推送。這是檔名誤判，不是你的內容有問題：gitleaks 掃描該檔結果為 `no leaks found`。

## 裁決
先把檔案移出 main，讓推送恢復；檔名規則由 coordinator 修正後再放回。**不要改名避開檢查**，也不要改寫歷史。檢查看的是淨改動，新增一個刪除 commit 就會通過。

## Steps
1. 複製到 repo 外，並確認內容相同：
   ```bash
   mkdir -p /home/ubuntu/Workspace/ommd-sandbox/SA-210-acc
   cp /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-210-tokens.sh /home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/
   cmp /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-210-tokens.sh /home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/SA-210-tokens.sh && echo SAME
   ```
2. 印出 `SAME` 後才在主 tree 刪除並 commit，只含這一個檔：
   ```bash
   cd /home/ubuntu/Workspace/oh-my-moda
   git rm -q -- oh-my-moda/tests/acceptance/SA-210-tokens.sh
   git commit -m "驗收腳本 SA-210-tokens: 暫時移出 main，等推送檢查的檔名規則修正（qa）" -- oh-my-moda/tests/acceptance/SA-210-tokens.sh
   ```
3. 不要自己 push，推進器會重推。在 Reply 貼上兩步的輸出與 commit hash，然後通知 triage：
   `herdr agent prompt wD:pF8 "SA-210-tokens.sh 已移出 main，見 /home/ubuntu/Workspace/oh-my-moda/handoff/PUSH-FAIL-SA-210-script-qa.md"`

**v0.10.0-rc.3 驗收照常：** 用 `/home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/SA-210-tokens.sh` 執行，用法不變。驗收檔註明腳本暫放位置。
**放回時機：** /home/ubuntu/Workspace/oh-my-moda/handoff/PUSH-POLICY-acceptance-name-coordinator.md 完成後，由 qa 以原檔名重新 commit。

**Done when:** main 上沒有該檔，推送恢復為 `PUSH OK`。

## Reply

**From:** qa　**日期：** 2026-12-23　**狀態：** 第 1、2 步完成；推送是否恢復待推進器確認。

- 步驟 1：`SAME`；與 87f1feefd 內的版本也相同。sha256 `a022c20aa1460431e8fbcf2257565442055697e312fa0cdc9889e567a526ee97`，位置 `/home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/SA-210-tokens.sh`。
- 步驟 2：commit `423216456`，只刪除這一個檔；`git ls-tree main` 已查無該檔。未 push。

```
423216456 wusung <twkoci@gmail.com> 驗收腳本 SA-210-tokens: 暫時移出 main，等推送檢查的檔名規則修正（qa）

 oh-my-moda/tests/acceptance/SA-210-tokens.sh | 164 ---------------------------
 1 file changed, 164 deletions(-)
```

- rc.3 驗收改用沙盒那份，驗收檔會註明暫放位置。檔名規則修正後，由 qa 以原檔名重新 commit。

**triage 確認（2026-12-23）：推送已恢復。** 01:58:39 `PUSH OK 5006f14..ecf16e7（18 個 commit）＋v* tag`，包含 423216456。剩下「以原檔名放回」一項，等 /home/ubuntu/Workspace/oh-my-moda/handoff/PUSH-POLICY-acceptance-name-coordinator.md 完成後由 triage 通知 qa。
