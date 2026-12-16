**Task ID:** MAIN-CI-fail-41b923d90cb2
**PR:** #251 https://github.com/wusung/oh-my-moda/pull/251
**分支：** MAIN-CI-fail-41b923d90cb2-swe-20261559
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261559
**Head：** d51e41801d39902e8d30e8aa6aae35bff4c140c1
**標題：** MAIN-CI-fail-41b923d90cb2：args.rs 802→775 行，args 超標缺陷已於主線修正；僅補寫 swe 筆記
**開立：** task_pr.py 2026-12-17 06:12:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是**

**Task ID:** MAIN-CI-fail-41b923d90cb2
**分支：** MAIN-CI-fail-41b923d90cb2-swe-20261559
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261559
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-swe-20261559.md
**git log --oneline main..HEAD:**
d51e4180 MAIN-CI-fail-41b923d90cb2: args.rs 超標缺陷已於主線修正（775 行 ≤ FILE_MAX=800、commands/args/ 子模組存在），此 worktree 於 main 之上無獨立提交，僅補寫 swe 筆記
**改了哪些檔與原因：**
docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md：尾追加 `## 2026-12-17 swe-20261559` 節，記錄退回項目（引用 verify-fail.md）、根因、教訓；不改程式碼。
**驗收條件：**
- args.rs 775 行 ≤ FILE_MAX=800；`commands/args/`（mod.rs／agent_prompt.rs／forward_subagent.rs）已存在；`python3 -I scripts/py/module_lint.py --report` 輸出 `MODULE-LINT OK 204`，args.rs 不在違規列表。
- `cargo check --workspace --tests` exit 0。
- `cargo test --workspace --no-fail-fast` 全綠，唯 `sa201_paste_collapse.rs` 2 個 PTY bracketed-paste 測試失敗，與 args.rs 無關，此 worktree 與 main 程式碼相同，屬 pre-existing，未動。
**說明：**
args.rs 802 > 800 超標缺陷（PR #218 SA-089 purge 所致）已於 main 透過 SA-250 修正（args.rs 壓回 775 行並拆出 `commands/args/`），此 worktree 程式碼與 main 完全相同（`git diff main HEAD -- crates/` 無差異），本輪無 crates/ 程式碼異動。PR 說明僅追加 `**純文件：** 是**` 以符合 merge-guard 對無 crates/ 變動之程式碼任務的說明要求；task PR 僅用來確認並記錄此狀態；是否開立／關閉任務由 lead/PM 裁決。

**已合入：** PR #251 9aafe218804b7d6dfa35cfad8300e6e0c66591ee（pr_merge.py）
