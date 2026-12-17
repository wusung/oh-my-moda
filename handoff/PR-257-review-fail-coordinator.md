**Task ID:** PR-257-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #257（`pr/plan-done-py`，https://github.com/wusung/oh-my-moda/pull/257）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-257-review.md 的 Reply 區。
2. 要修：在原分支 `pr/plan-done-py` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 7a5d56652a00081856e943560c0d55e7bf77e624）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `7a5d56652a00081856e943560c0d55e7bf77e624`；handoff/PR-257-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-257-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-257-review.md）]
> 
> **Head：** 7a5d56652a00081856e943560c0d55e7bf77e624
> **Review：** FAIL
> - scripts/py/plan_done.py｜實作缺陷｜`MARK = re.compile(r"^\s*(- )?\*\*規劃完成[：:]")` 不要求結尾的 `**`，與被替換的 awk 條件 `/^[[:space:]]*(- )?\*\*規劃完成(：|:)\*\*/` 及 repo 規範（work_audit.py CLOSE_RE、release.md `**規劃完成：**`）不符；`**規劃完成：尚未，待補測試**` 會被誤判為「規劃完成」，導致 release.sh 提前切該版 rc.1。應改為 `r"^\s*(- )?\*\*規劃完成[：:]\*\*"`，並補回落否決測試（`## Reply\n**規劃完成：尚未，待補測試**\n` 須回傳 False）。
> 
> 其餘改動（lib-release.sh 換用 python3 呼叫、新增測試檔）無誤；僅上述正則語意不同足以阻合，修正後請重推。

## Reply
**修正完成：** ae138cbf（2026-12-17）。採納意見：`plan_done.py` MARK 要求結尾 `**`，粗體內只允許空白或日期（YYYY-MM-DD[ HH:MM[:SS]]），`**規劃完成：尚未，待補測試**` 不算完成；test_plan_done 補回落否決案例。已以 pr-open.sh 重推，待重新 review。

**Done：** PR #257 head ae138cbf 已於 2026-12-17T00:54Z 由流程合入 main，本單結案。
