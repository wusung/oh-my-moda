**Task ID:** D-139
**PR:** #1074 https://github.com/wusung/oh-my-moda/pull/1074
**分支：** D-139-swe-20262748
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-139-swe-20262748
**Head：** fd48837e25a59ffc3051e0398f1a4c5a84cea8b2
**標題：** D-139: /code-review 背景審查顯示狀態列與 token 用量
**開立：** task_pr.py 2026-12-31 13:19:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
TASKPR OPEN

**暫緩合併：** 閒置時狀態列不會重畫，審查耗時停在開始的秒數，不符驗收「遞增的耗時」；`ultra` 的 token 固定為 0。lead 寫修正設計，修正並通過審查後由 lead 刪除本行。

lead 更正（2026-12-31）：上面「閒置時狀態列不會重畫」不成立，等待輸入時每 100ms 會檢查模式列並重畫。仍暫緩的原因是 `ultra` 的 token 固定為 0，以及缺少秒數增加與完成後消失的端到端測試；修正由 `/tmp/lead-139/run.sh` 套用並重推，通過後由 lead 解除。
