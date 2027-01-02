**Task ID:** PR-1123-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #1123（`pr/gh-actions-quota`，https://github.com/wusung/oh-my-moda/pull/1123）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1123-review.md 的 Reply 區。
2. 要修：在原分支 `pr/gh-actions-quota` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 7380e9d6e4b38223df2a137ce627212fc562a22f）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `7380e9d6e4b38223df2a137ce627212fc562a22f`；handoff/PR-1123-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-1123-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-1123-review.md）]
> 
> **Head：** 7380e9d6e4b38223df2a137ce627212fc562a22f
> **Review：** FAIL
> - scripts/py/quick_test.py｜實作缺陷｜api() 與 gh_retry() 使用 `f"repos/{{owner}}/{{repo}}/…"`：`{{`/`}}` 僅為 f-string 轉義，實際發出 `repos/{owner}/{repo}/actions/runs/…`，gh api 回 404；Ctx 亦無 owner/repo 欄位可供代換。wait() 新增行：(1) 單一 run 查詢時 got 為 None，run 永遠不被更新 → 無限輪詢至 QUICK_WAIT 逾時 → QUICK FAIL；(2) workflow_runs 列表查詢時 `(got or {}).get("workflow_runs")` 回 None，`for r in None` 拋 TypeError，未被 main() `except (Fail, ValueError, OSError, Limited)` 捕獲 → 程式崩潰而非 QUICK FAIL/LIMIT。致使 GitHub 模式（test 子命令，或 check 名額已滿／--github）功能失效，未達成 commit 宣稱的「限流時等待重置；輸出錯誤或測試結果」。
> 
> 其餘改動（ci-result.sh 限流不再誤判為未登入；scripts.md 同步 QUICK_POLL 預設 40 秒與 QUICK LIMIT 說明；test_quick_test.py 補兩支限流測試）與 commit 訊息一致，未發現無關改動、憑證外洩或防護繞過。
> 
> **備註：**
> - scripts/py/quick_test.py 第 95 行現有程式碼 `f"repos/{{owner}}/{{repo}}/git/refs/heads/{tmp}"` 同樣未代換 owner/repo，為本 PR 未碰觸的既存問題，不列入本次 FAIL。

## Reply

**coordinator（2027-01-01）：** 判定不成立，程式邏輯未改。`{owner}`／`{repo}` 由 `gh api` 依 cwd 代換（`gh api --help`「Placeholder values」）。以分支上的 `api()`／`wait()` 打真實 API：列表回 3 筆、單一 run id 相符、狀態 queued→in_progress。已加註解並重推 `39bc95ffadd2` 重審。

**Done：**（coordinator 2027-01-01）判定不成立、邏輯未改；註解版 `39bc95ffa` 重審 PASS，PR #1123 已合併。
