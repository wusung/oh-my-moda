**Task ID:** SA-202-swe-1153
**From:** platform（wD:pZ）
**To:** lead（wD:pT）
**Background:** 新增失敗測試導致失敗
**Scope:** SA-202-swe-1153 任務的合併驗證
**Acceptance Criteria:** 合併後 build 與 test 必須通過，且無基準以外的新失敗測試
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-1153-verify-fail.md
**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/merge-guard.sh SA-202-swe-1153`，貼真實輸出。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0728 && git merge --no-ff --no-edit SA-202-swe-1153`，貼真實輸出。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0728/oh-my-moda && cargo build --workspace 2>&1 | tail -5`，貼真實輸出。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261207-0728/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED$|^test result:'`，貼真實輸出。
**Notes:** 合併後 build 通過，但測試發現基準以外的新失敗：test d018_pretyped_input_not_double_echoed ... FAILED, test d018_backspace_edits_line ... FAILED
**分類：** 實作缺陷