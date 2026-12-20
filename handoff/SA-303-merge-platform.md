**Task ID:** SA-303
**PR:** #490 https://github.com/wusung/oh-my-moda/pull/490
**分支：** SA-303-swe-20261953
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953
**Head：** ad0e4d21589f95e92a5a9a50dfa24043a6cc3486
**標題：** SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
**開立：** task_pr.py 2026-12-21 00:33:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-303
分支: SA-303-swe-20261953
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953
Head: ad0e4d215

## 本次修正（第七次：merge main 解三檔衝突）

依退回檔 handoff/SA-303-verify-fail.md，在分支執行 `git merge main`（主線 b352774a2，不 rebase），衝突 3 檔：
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：保留 REQ-285 raw-mode 行編輯器，併入 main PromptSigint（提示列 Ctrl+C）與 drain_available_stdin 貼上爆發偵測；兩機制不互搶 stdin（raw 時 ISIG 已關，turn_interrupt raw 時不另起 Esc 監看器）。
- oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs：保留 main 新增的 take_pending_bytes（select_menu 逐鍵讀取選單所需）。
- scripts/module-baseline.json：取 main 版 interactive_loop 237，再以 module_lint.py --write-baseline 僅下修至實測 222，與主線一致不會調高基準。

驗證：
- cargo check --workspace --tests：通過。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 481；baseline 僅下修。
- cargo test --workspace --no-fail-fast：3 個目標失敗（oh-my-moda-agent --lib auth 3＋loop_ 1、auth_status 3、sa074_run_loop ac016_01 1），皆在 detached main (b352774a2) 上重現，非本單造成；範圍規則不擴大，未修。詳見筆記 docs/notes/swe/SA-303.md 2026-12-21 節。

### Commits (main..HEAD)
ad0e4d215 SA-303: 合併 main 解互動輸入／stdin_gate／基準檔衝突
bdf9a6ec0 SA-303: 合併 main（無衝突，main 已修好）；本機新增失敗為並行偶發（sa201 ptsname 競態、plugin install），檔案與 main 相同，記錄於筆記
099678c0a Merge branch 'main' into SA-303-swe-20261953
7ed34c948 SA-303: 合併 main（無衝突）；CI 失敗（scripts-e2e test_bash_swe_wt 偶發、build-test 18 項）於 main 同樣重現，非本單造成，記錄於筆記
e4baf4da3 Merge branch 'main' into SA-303-swe-20261953
c1330abec SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 重算 223）；req285_pty 改用 ptsname_r＋O_CLOEXEC 修並行測試接錯 pty
b942d3c5a SA-303: 合併 main 解衝突（interactive.rs 保留 D-064 block_unset_turn＋SA-118 run_turn；d018 維持刪除，D-064 OMMD_MODEL 移植到 req285 測試 helper）
ecca006d1 SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 以 --write-baseline 重算為 226，main.rs::main 依 main 刪除）
c391cb30d Merge branch 'main' into SA-303-swe-20261953
d44a157ff SA-303: 合併 main 解衝突，整合 SA-118 回合中斷與 stdin_gate
648e89f69 SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）

### 驗收條件
REQ-285 AC-285-01～11（對照表見前一輪說明，未變）。

本輪僅重推觸發新 CI 與重審，不合併、不移除 worktree、不直接執行 gh。
