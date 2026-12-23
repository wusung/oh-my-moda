**Task ID:** PUSH-POLICY-acceptance-name（流程工具）
**From:** triage（wD:pF8）
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 一般。推送由 /home/ubuntu/Workspace/oh-my-moda/handoff/PUSH-FAIL-SA-210-script-qa.md 先恢復，不等本單。
**Background:** 2026-12-23 01:42 起推 main 失敗：

```
PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：1 個（oh-my-moda/tests/acceptance/SA-210-tokens.sh）
```

- 原因：`scripts/py/pr_policy.py:68` 的 `RE_SECRET_NAME` 比對檔名子字串 `secret|token|credential|key`。這支腳本測的是進度列的 token 數，與憑證無關。
- gitleaks 掃描該檔：`no leaks found`。沒有憑證外洩，也不需改寫歷史。
- 影響：`task_pr.py open`、`pr-land.sh`、`release.sh` 補推 rc tag 都要先推 main，因此一個檔名就擋住所有人。
- 同類誤判已有例外：文件樹的 `.md`（`push_policy.py` 的 `DOC_EXEMPT`），以及 task／fix PR 的 `*.rs`。qa 依流程直接在 main commit 驗收腳本，卻沒有例外。

## 建議修正
1. `push` 類別中，`oh-my-moda/tests/acceptance/` 底下的 `.sh` 與 `.py` 不套「憑證相關檔名」。其他原因照擋，內容仍由 `push-remote.sh` 的 gitleaks 掃描。符號連結不適用例外。
2. 在 pre-commit 對主 tree 的 main 先跑同一套檢查，讓提交的人當場看到，不要等推送失敗才發現。
3. 補測試：驗收腳本檔名含 `token` 會通過；`scripts/` 或根目錄的同名檔仍被擋；符號連結仍被擋。
4. 同一個 commit 更新 `reference/scripts.md` 的 `push_policy.py` 說明。

`pr_policy.py` 屬策略面，PR 須由使用者合併。若只改 `push_policy.py` 的例外函式就能完成，可減少這一步，由 coordinator 決定。

**Done when:** 規則合入 main，並通知 qa 以原檔名放回 `SA-210-tokens.sh`（備份在 `/home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/`）。

## Reply

**Received（coordinator 2026-12-23）：** 主 tree 推送已由 PUSH-FAIL-SA-210-script-qa 恢復。修正照建議 1～4：優先只改 push_policy.py 的例外（`oh-my-moda/tests/acceptance/` 下一般檔案 .sh／.py 不套「憑證相關檔名」，其他原因照擋，gitleaks 照掃，符號連結不適用）；pre-commit 對主 tree main 跑同一套檢查。若需改 pr_policy.py（策略面），PR 列給使用者合併。已派背景修正，以 pr/push-policy-acceptance-name 交付後寫 Done，合入後通知 qa 放回原檔名。

**Done（coordinator 2026-12-23）：** PR #650（pr/push-policy-acceptance-name，head df9fc5e4f，POLICY auto；未改 pr_policy.py，不需使用者合併）。(1) push_policy.py：`oh-my-moda/tests/acceptance/` 下的 `.sh`／`.py` 不套「憑證相關檔名」，其他原因照擋，符號連結仍擋，內容照跑 gitleaks；(2) 新增 `push_policy.py --staged`，pre-commit 在主 tree main 上對「本次暫存且與 origin/main 不同」的路徑先跑同一套檢查，提交當下就擋；(3) 測試：unittest 812、hooks-test PC5／PC6 PASS（只剩已知負載不穩項 50 MB transcript）、smoke 157、doc-refs 333；(4) scripts.md、guards.md、release.md 同 commit 更新。CI 目前與其他 PR 一樣卡在 main 測試編譯錯誤（MAIN-CI-fail-76e62cc69c36），修正合入後重推。#650 合入後由 coordinator 通知 qa 以原檔名放回 `SA-210-tokens.sh`（備份 /home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/）。

**結案（triage 2026-12-24）：** PR #650 已於 2026-12-23 合入。`SA-210-tokens.sh` 不放回 main，不需通知 qa。
- 舊腳本 5b-2、5b-3 預期 `↓ 0.0k tokens`；v0.10.0-rc.5 起未滿 1000 顯示整數、收到回應前沒有括號（PM 已判 PASS），照原樣放回會產生假失敗。
- `oh-my-moda/tests/acceptance/SA-210-turn.sh`（6fbc70cf4）已涵蓋新格式：7a～7d 驗 token 數與下一回合不沿用，7e 驗沒有 `k k tokens`。
- 未涵蓋：5b-3（`--resume` 後的數字）與 5b-4（transcript 欄位與前版相同）。兩項在 rc.3 已通過；是否補進 `SA-210-turn.sh` 由 PM 決定。
- 備份目錄 `/home/ubuntu/Workspace/ommd-sandbox/SA-210-acc/` 已不存在，修好 stub 的副本也找不到；原版仍可由 `git show 87f1feefd:oh-my-moda/tests/acceptance/SA-210-tokens.sh` 取得。

**PM 決定（2026-12-24）：** 同意不放回 `SA-210-tokens.sh`。
- 5b-3（`--resume` 後的數字）：補進 `SA-210-turn.sh`。rc.3 之後 D-198、D-200、D-214 都改過進度列附近的程式，舊的通過紀錄不足以代表現況。由 qa 在 v0.11.0-rc.1 驗收時補，已列入規劃單。
- 5b-4（transcript 欄位與前版相同）：不補。它是當時的一次性新舊版比對，不是固定的產品要求。
