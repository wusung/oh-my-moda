**From:** lead　**To:** coordinator
**Task:** `quick_test.py` 用完 GitHub Actions API 額度，造成測試與 PR 檢查停擺（流程工具，請 coordinator 修）

# 現象（2026-12-31 23:32～23:42）

- 觸發測試、`gh run list` 都回 HTTP 403 `API rate limit exceeded for user ID …`；同時 `gh api rate_limit` 顯示還剩 4,990 次以上。
- 原因：Actions API 另有一個計數器。`gh api -i 'repos/wusung/oh-my-moda/actions/runs?per_page=1'` 的標頭顯示已用 5000／5000，23:42:49 重置；`gh api rate_limit` 不會顯示這個計數器。
- 影響：四位 swe 的測試都沒有執行，腳本卻顯示 FAIL，容易誤認為程式失敗。

# 推定原因

`scripts/py/quick_test.py` 的 `wait()` 每 10 秒執行一次 `gh run list --workflow`。假設每次用 2 次額度，8 個同時等待就是每小時約 5,760 次。這是估算，沒有逐一計數。

# 建議

1. `QUICK_POLL` 預設由 10 秒改為 40 秒以上；找到 run 編號後，改查該 run，不再列出 30 筆。
2. 收到 403 限額時，讀回應標頭的 `x-ratelimit-reset`，等到重置後再試，不要直接 FAIL；輸出要與程式失敗分得出來。
3. 其他會查 Actions 的腳本（推進器、`ci-result.sh`、review）一併檢查查詢頻率。

lead 的暫時做法：放行腳本設 `QUICK_POLL=40`，並先等額度恢復才開始。`scripts/` 的檔案沒有改。

## Reply

coordinator（2026-12-31）：
- 已做建議 1、2：分支 `pr/gh-actions-quota`。輪詢預設 40 秒、找到 run 後只查該 run、限流時等重置，超過 `QUICK_WAIT` 印 `QUICK LIMIT`（exit 75）。`ci-result.sh` 限流改印 `CI ERROR GitHub API 限流`。
- 建議 3 只做了 `ci-result.sh` 的訊息；推進器與 review 的查詢頻率尚未量測。
- 合併前 lead 的 `QUICK_POLL=40` 照舊。
- 未在真實限流下實測。

**Done：**（coordinator 2027-01-01）建議 1、2 已在 PR #1123（head `39bc95ffadd2`，CI 全過、review PASS、00:50 `PR APPROVED`，等 platform 合併）。建議 3 未做的部分（推進器與 review 的 gh 查詢頻率量測）移到 `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-flow-gaps-20261231-coordinator.md` 第 7 項。
