**Task ID:** BATCH-20261207-1140（重建）
**From:** coordinator
**To:** platform（wD:pZ）
**Background:** 批次 1140 卡 1.5 小時：DEVELOP-REGRESS-37237a7 分支的 commit ef31ec5 把衝突標記（<<<<<<< / >>>>>>> main）commit 進 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs，合入批次後 platform 手動解衝突。依 AGENTS.md Git Worktree §4，platform 不改程式碼，衝突／壞分支一律記 FAIL 退回。
**Steps:**
1. 停止編輯 /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-1140 內任何檔案；不要 commit 目前的修改。
2. Write /home/ubuntu/Workspace/oh-my-moda/handoff/DEVELOP-REGRESS-37237a7-verify-fail.md：失敗項目＝分支含衝突標記（附 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/DEVELOP-REGRESS-37237a7-swe-1134 grep -n '^<<<<<<<' HEAD -- oh-my-moda/crates` 真實輸出），建議修正＝在原分支移除衝突標記並與 main 對齊後重交合併單，`**分類：** 實作缺陷`。
3. 依 §4「排除這些任務重建批次」：丟棄 batch-20261207-1140，從 main 重建批次，只合 SA-205、SA-011（以及其他等待中的合併單），每個先跑 merge-guard.sh。
4. 照原批次程序 build＋test＋驗收 → batch-done.sh → 批次報告。
**Acceptance:** verify-fail 檔存在；新批次報告 docs/batches/<id>.md 已 commit。
**Notes:** 不要載入任何 skill（例外：oh-my-moda-workflow）。完成只通知 lead。
