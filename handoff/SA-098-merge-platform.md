**Task ID:** SA-098
**PR:** #277 https://github.com/wusung/oh-my-moda/pull/277
**分支：** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**Head：** c7b2a84abf81b54aaa643ae59b6e3ea1afb20f6f
**標題：** SA-098: 修正 Keybindings PR 檢查失敗（baseline 還原、meta 修飾鍵、保留鍵 continue、+ 空白警告）
**開立：** task_pr.py 2026-12-17 19:41:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-098 Keybindings（REQ-078）PR 檢查修正

## 任務與分支
- Task ID: SA-098
- 分支: SA-098-swe-20261608
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
- 派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-swe-20261615.md
- 原 PR: #277（head 599952e7，review agent FAIL，未合併）

## 本次修正與原因
依 2026-12-17 19:19 PM 釐清完成內容：
1. scripts/module-baseline.json：interactive.rs::interactive_loop 基準由 270 還原 277（該檔未被本 PR 異動）；僅保留 settings.rs 1529→1519 的 baseline 下修，確保 `python3 -I scripts/py/module_lint.py` exit 0、未引入新違規。
2. keybindings.rs modifier_flags：`meta` 修飾鍵歸入 meta 旗標分支（與 `cmd|command|super|win` 等价），不再映射到 alt，使 `meta+x` 與 `cmd+x` 等价。
3. keybindings.rs KeybindingsIndex::build：命中保留鍵後 `continue`，略過該綁定並僅保留警告（FR-078-05 / AC-078-04，保留鍵不得被綁定）。
4. keybindings.rs build：`ctrl+ k` 類 `+` 旁空白輸入先發出 `has_plus_space` 警告，再正常化解析為 chord `ctrl+k`；警告在解析成功前發出，非不可達分支。
5. commands/keybindings/tests.rs：保留鍵不入索引，binding_count 改為 2，補保留鍵不入索引斷言。
6. docs/notes/swe/SA-098.md：新增 `## 2026-12-17 swe-20261615` 筆記（結果、根因、教訓）。

## git log --oneline main..HEAD
c7b2a84a SA-098: 修正 PR 檢查失敗（baseline 還原、meta 修飾鍵、保留鍵 continue、`+` 空白警告）
599952e7 SA-098: 實作 Keybindings（REQ-078）

## 驗收條件
- cargo check --workspace --tests：EXIT=0（已本機通過）
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（已本機通過，812 passed / 0 failed）
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，未引入新違規（已本機通過；interactive_loop 僅 SHRINK 通知，無新違規）
- commit 訊息含 SA-098（c7b2a84a）

不合併、不直接執行 gh、不移除 worktree；重推後同一張 PR 更新、重新 review。
