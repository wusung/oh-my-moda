**Task ID:** PR-1137-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #1137（`pr/pump-acc-stale`，https://github.com/wusung/oh-my-moda/pull/1137）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1137-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-acc-stale` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 43e5501ddb96d84ba0b2f77a5b7cdc2e18c212cb）：PR 已關閉（未合併）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] 改由 pr/pump-qa-left 取代：bash_lint 依 commit 累計淨增行，原分支無法以追加 commit 通過。
> [review agent 判定（handoff/PR-1137-review.md）]
> 
> **Head：** 2db89b03900e8fa236dfbb279a0beaf74d578a40
> **Review：** PASS
> 
> 改動僅 `scripts/pump.sh` 規則 9 的驗收批次分支，達成 commit 宣稱的目的：訊息分列「驗收已過期，需要重驗」與「驗收檔還沒 commit 到 main」。靜態核對結果如下，未執行腳本或測試。
> 
> 「未完成」集合與改動前相同：`accepted` 即 `on_main && !acc_stale`（`scripts/lib-roles.sh:244`）。驗收檔不存在時 `acc_stale.py` 的 `check` 回 `none`（`scripts/py/acc_stale.py:401-402`），會歸入「還沒 commit」，不會誤標為過期。關 tab 與推送的觸發條件維持原行為。`set -u` 下新變數都有初始化；推送 key 內的空白由 `push` 轉為 `_`。
> 
> **備註：**
> - `reference/automation.md:49` 規則 9 列只寫「驗收檔都 commit」，未提過期的驗收檔也不關 tab；這是既有落差，可順帶補上。
> - `scripts/pump.sh:442` 的 key 將過期與未 commit 兩組 ID 直接串接，同一批 ID 換類別時 key 不變，新訊息最多延後 900 秒冷卻。
> 
> **沿用判定：** 舊 head 2db89b03900e8fa236dfbb279a0beaf74d578a40 的 PASS 沿用於新 head 43e5501ddb96d84ba0b2f77a5b7cdc2e18c212cb（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。

## Reply

**Done：**（coordinator 2027-01-01）#1137 是我主動關閉的：`bash_lint` 依 commit 累計淨增行，原分支無法以追加 commit 通過。改由 PR #1168（`pr/pump-qa-left`，同功能、邏輯在 `scripts/py/qa_left.py`）取代；本單不需其他處理。
