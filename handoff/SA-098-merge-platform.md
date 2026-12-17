**Task ID:** SA-098
**PR:** #277 https://github.com/wusung/oh-my-moda/pull/277
**分支：** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**Head：** de6990bf3fbfd67fa2195f544653069a91170b33
**標題：** SA-098: 修正 Keybindings PR 檢查失敗（baseline 實測值、解析失敗不 exit）
**開立：** task_pr.py 2026-12-17 20:20:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-098 Keybindings（REQ-078）PR 檢查修正（第二輪）

## 任務與分支
- Task ID: SA-098
- 分支: SA-098-swe-20261608
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
- 派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-swe-20261619.md
- 原 PR: #277（head c7b2a84a，review agent FAIL，未合併）

## 本次修正與原因
依 2026-12-17 20:01 PM 釐清完成內容：
1. scripts/module-baseline.json：以 `python3 -I scripts/py/module_lint.py --write-baseline` 重測；interactive.rs::interactive_loop 基準由 277 下修為實測 270（該檔未被本 PR 異動），settings.rs 維持實測 1519（釐清單引用 1520 為尾端空行計數差異，以工具實測為準），確保 `python3 -I scripts/py/module_lint.py` exit 0（LINT_EXIT=0）、未引入新違規。
2. crates/oh-my-moda-cli/src/commands/keybindings.rs run()：解析失敗分支不再 `std::process::exit(1)`，改為僅 `eprintln` 記錄警告並繼續，CLI 仍可啟動並使用預設綁定，註解與實作一致，符合 NFR-078-02「keybindings 檔解析失敗不得使 CLI 無法啟動；退回預設綁定並記錄警告」。
3. docs/notes/swe/SA-098.md：補 `## 2026-12-17 swe-20261619` 筆記（結果、根因、教訓）。

meta 修飾鍵分支、保留鍵 continue、`+` 空白預警已在前一輪修正，本次不再重複改動（僅修本任務的問題）。

## git log --oneline main..HEAD
de6990bf SA-098: 修正 PR 檢查失敗（settings.rs baseline 實測值、keybindings 解析失敗不 exit）
c7b2a84a SA-098: 修正 PR 檢查失敗（baseline 還原、meta 修飾鍵、保留鍵 continue、`+` 空白警告）
599952e7 SA-098: 實作 Keybindings（REQ-078）

## 驗收條件
- cargo check --workspace --tests：EXIT=0（本機通過）
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（本機通過，全部目標 green）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，未引入新違規（本機通過）
- commit 訊息含 SA-098

不合併、不直接執行 gh、不移除 worktree；重推後同一張 PR 更新、重新 review。
