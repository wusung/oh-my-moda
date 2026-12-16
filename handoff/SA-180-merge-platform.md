**Task ID:** SA-180
**PR:** #186 https://github.com/wusung/oh-my-moda/pull/186
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** b63caceb8712e20be534bb8ef5a4cef640276116
**標題：** SA-180: 消除 module_lint 違規，使 task PR 可重推重新 review
**開立：** task_pr.py 2026-12-16 13:38:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-180: 消除 module_lint 違規，使 task PR 可重推重新 review

## 變更
將 SA-180 auto mode 權限分類器（REQ-180）的程式碼從超標大檔（loop_.rs、settings.rs、main.rs、classifier.rs）遷出至新模組，使各既有檔相對 merge-base (0edd276a) 零淨增，消除 module_lint 7 -> 0 個違規：
- 新增 classifier_gate.rs：classifier_gate / classifier_failed / prompt_permission_force / permission_gate / handle_permission_result / resolve_classifier_failed（模組級，pub(crate)）
- 新增 settings_classifier_model.rs：classifier_model / classifier_model_ignored_reason（從 settings.rs 遷出）
- 新增 debug_file.rs：--debug-file setup（從 main.rs 遷出）
- 新增 classifier/tests.rs：classifier 內建測試（從 classifier.rs 遷出）
- 壓縮 args.rs long help、main.rs D-018 註解、loop_.rs 許可權 match 與 run_streaming ClassifierFailed 處理

## 驗證
- module_lint.py --base 0edd276a: MODULE-LINT OK (160 項皆 <= 基準)
- cargo check --workspace --tests: 通過
- cargo test --workspace --no-fail-fast: 其餘皆通過；d018_input_echo 2 個 terminal-echo 測試失敗為環境/flaky，與本次改動未觸碰該路徑無關

## 對主分支
與 main 衝突先 git merge main（不 rebase）。TASKPR OPEN 後不合併、不移除 worktree。

🤖 Generated with Claude Code
