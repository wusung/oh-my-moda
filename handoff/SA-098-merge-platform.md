**Task ID:** SA-098
**PR:** #313 https://github.com/wusung/oh-my-moda/pull/313
**分支：** SA-098-swe-20261690
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690
**Head：** 4bc034ca97ae51288f030b41edb5680b3f9afd89
**標題：** [SA-098-swe-20261690] SA-098 Keybindings 實作（REQ-078）：修正 PR #313 檢查失敗並重推
**開立：** task_pr.py 2026-12-18 16:48:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-098 Keybindings 實作（REQ-078）：修正 PR #313 檢查失敗並重推

Task ID: SA-098
分支: SA-098-swe-20261690
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690
派工單: handoff/SA-098-swe-20261707.md
退回檔: handoff/SA-098-verify-fail.md（修正範圍；無「屬其他任務／阻塞於其他 REQ」條件）
驗收條件: handoff/SA-098-merge-platform.md（cargo check / cargo test 皆通過、LINT_EXIT=0 且未引入新違規）

本次修正與原因：
- PR #313 與 main 衝突（退回原因：衝突，head 4f9278984）：於 worktree 執行 `git merge main`（不 rebase），解決 app.rs（D-026 session/task 驗證輔助函式與 remote_control_suffix）及 settings.rs（doc 註解）衝突，完成合併提交 4bc034ca9。
- module_lint 新違規：merge 後 settings.rs 成長至 1531 行（> 基準 1529），移除未使用的 keybindings 重出口及一行 doc 註解回到 1529 行；baseline 不調高、未引入新違規。`python3 -I scripts/py/module_lint.py` exit 0（MODULE-LINT OK）。
- 實作缺陷（前輪 4f9278984 已落實，合併後保留）：meta 修飾鍵歸入 cmd 分支，使 meta+x 與 cmd+x 等价；保留鍵命中後 continue、僅保留警告（FR-078-05 / AC-078-04）；ctrl+ k（`+` 旁有空白）先發出「parsed as chord（whitespace around '+')」警告，隨後解析為 chord ctrl+k（AC-078-06）。
- docs/notes/swe/SA-098.md：增 2026-12-18 swe-20261707 筆記（結果／根因／教訓），與修正同一個 commit 4bc034ca9。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690 log --oneline main..HEAD：
4bc034ca9 SA-098: 合併 main 並解決衝突，修正 module_lint 基準違規（REQ-078）
4f9278984 SA-098: 修正 PR #313 module_lint 新違規並修正 keybindings meta 修飾鍵映射（REQ-078）
e59746edd SA-098: 實作 Keybindings（REQ-078）：keybindings.json 模型、解析驗證與 /keybindings 指令

本機驗證結果（CI 仍為最終判定）：
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK，exit 0。
- cargo check --workspace --tests：通過。
- cargo test --workspace --no-fail-fast：0 失敗。

**已合入：** PR #313 c69f690a569ce5fcb05d376487d2c7e6b9088926（pr_merge.py）
