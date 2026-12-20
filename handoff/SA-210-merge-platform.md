**Task ID:** SA-210
**PR:** #545 https://github.com/wusung/oh-my-moda/pull/545
**分支：** SA-210-swe-20262090
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262090
**Head：** ef5595c9442b3e9cfc05a834998d22bc6954933f
**標題：** Redo 還原底部列字串為 REQ-207 FR-207-04 (shift+tab to cycle)
**開立：** task_pr.py 2026-12-21 04:28:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210
**分支：** SA-210-swe-20262090
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262090
**本交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262090.md

## 退回原因與本次修正
QA 驗收（docs/acceptance/SA-210.md，2026-12-17 重驗）：❌ #2 對話區佈局、#5 工作中進度、#6 完成後耗時、#11 工作中輸入框持續顯示；其共同根因為「模型呼叫迴路未在互動模式產生回應（model=moda HTTP 400 `Invalid model name passed in model=moda`）」，屬基礎設施問題，非 code 單獨可修復；--print 非互動模式可正常回應。

本輪僅修可在 code 層驗證的缺陷：
- `crates/oh-my-moda-cli/src/render.rs` `fixed_bottom_status`：底部列字串由 `(Shift+Tab not supported)` 改為 REQ-207 FR-207-04 字面 `(shift+tab to cycle) esc to interrupt {N} agents`（Manual：`⏵⏵ (shift+tab to cycle) esc to interrupt {N} agents`；其他模式：`<label> · (shift+tab to cycle) esc to interrupt {N} agents`）。同時修正 main 上導致 ommd 永不被判 idle（`scripts/lib-roles.sh` 閒置偵測正規式要求此字面）的缺陷。
- `crates/oh-my-moda-cli/tests/sa203_redo_status_mode.rs`：同步兩條精確斷言。
- 新增 `docs/notes/swe/SA-210.md`：Redo 筆記（結果／根因／教訓）。

## 本機驗證
- `cargo check --workspace --tests`：通過（僅預先存在 dead_code 警告，無錯誤）
- `cargo test --workspace --no-fail-fast`：`sa203_redo_status_mode` 2/2 通過；`ommd` bin 313/313 通過。`auth_status` 與 agent `auth`/`loop_` 測試失敗為預設環境缺失憑證（與本改動無關，CI 為最終判定）。

## main..HEAD
ef5595c94 SA-210: Redo 還原底部列字串為 REQ-207 FR-207-04 (shift+tab to cycle)，修 idle 判斷失效

## 驗收條件
- AC-207-04 底部列：`⏵⏵ (shift+tab to cycle) esc to interrupt N agents`
- AC-207-10 現有測試相容：`cargo test --workspace`（預設環境缺失憑證導致的 auth/loop 失敗除外，CI 最終判定）

**已合入：** PR #545 bc18d8583eeda5a93fe439cb142d84375106b5f1（pr_merge.py）

**已合入：** PR #545 bc18d8583eeda5a93fe439cb142d84375106b5f1（pr_merge.py）
