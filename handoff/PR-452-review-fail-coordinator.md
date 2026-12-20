**Task ID:** PR-452-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #452（`pr/regress-home-guard`，https://github.com/wusung/oh-my-moda/pull/452）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-452-review.md 的 Reply 區。
2. 要修：在原分支 `pr/regress-home-guard` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head bd363c43dbce46f7066146032faf56503e3c2189）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `bd363c43dbce46f7066146032faf56503e3c2189`；handoff/PR-452-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-452-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-452-review.md）]
> **Head：** bd363c43dbce46f7066146032faf56503e3c2189
> **Review：** FAIL
> - scripts/regress-acceptance.sh｜實作缺陷｜主跑回傳 86（腳本已改動 Claude Code 設定）時，第 332 行只設 r=FAIL、HGSTOP，仍進入第 334～339 行的失敗分類；任務已有 ACCEPTANCE PASS 且上一份報告未列（新任務，正是 SA-089 這類情況）時會呼叫 base_fails，用基準執行檔在真實 HOME 再跑一次同一支已知會破壞設定的腳本，第 340 行的 break 要到這之後才執行。結果與「命中即中止本輪、只偵測不寫」相反：使用者 ~/.claude.json／~/.claude/settings*.json 可能被再破壞一次（例如 Claude Code 在兩次執行之間補回的 projects 條目被第二次 purge 清掉）。修正：rc=86 時直接把該 id 加入 newfail 並 break，不進入 prevtxt／base_fails 分類；release-e2e 補一個「新任務＋BASEBIN 存在＋腳本改 Claude 設定 → 基準不重跑」的案例。
> 
> 其餘部分已核對：regress_home_guard.py 的快照（私有暫存、0600）、~/.claude.json 只在 projects 條目消失／信任旗標由 true 變非 true／檔案消失或非 JSON 時判為破壞性改動、Claude 設定不還原不搬移、~/.ommd/settings.json 以複本還原或把新建檔改名移開、憑證路徑排除清單、.regress-skip 解析與 SKIP 列，以及 lifecycle.md／scripts.md 的同步說明，都與 commit 宣稱一致。checks.md 標記的 test_regress_home_guard.py:125（master_key）只是假 HOME 內的測試路徑字串，不是憑證外洩。release-e2e 每個案例都用假 HOME，新增案例不會寫到真實 HOME。順帶提醒（不影響判定）：任何驗收腳本或 moda_env 自己以 exit 86 結束時，也會被當成 HOME-GUARD 中止。

## Reply
