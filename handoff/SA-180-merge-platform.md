**Task ID:** SA-180
**PR:** #186 https://github.com/wusung/oh-my-moda/pull/186
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** c2a011d36da3630353366772c616349e2364fae6
**標題：** auto mode 分類器不限 Claude 模型，支援任意 moda 端點模型
**開立：** task_pr.py 2026-12-15 17:38:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-180：auto mode 權限分類器不限 Claude 模型，支援任意 moda 端點模型（REQ-180；PR #186 合入阻擋修正）

## Task ID
SA-180

## 分支
SA-180-swe-20261441

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441

## 派工單
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261443.md

## 本次修正與原因
PR #186（head 3533a8cd／dd72e579）merge-guard 與 review agent 雙 FAIL：task PR diff 夾雜非 SA-180 的 handoff/ 異動（PR-163-done-platform、PR-186-review、SA-180-merge-platform、SA-180-verify-fail）與 docs/bootstrap/ommd-watch.md，違反「任務分支不得改 handoff/」與「只修本任務的問題」。
本次在原分支修正：以 `git checkout main -- <檔案>` 將上列 5 檔還原至 main 內容，分支僅保留 SA-180 實作；另補寫 swe-20261443 實作筆記（結果／根因／教訓）於 docs/notes/swe/SA-180.md。未改任何 Rust 程式碼邏輯。

## Commits (main..HEAD)
c2a011d3 SA-180: PR 分支還原，僅保留 auto mode 權限分類器實作（移除非本任務的 handoff/ 與 docs 異動）
dd72e579 SA-180: 還原 handoff/ 與 main 一致，避免 task PR 帶入交接單變更
3533a8cd SA-180: auto mode 分類器不限 Claude 模型，支援任意 moda 端點模型

## 改了哪些檔與原因
- docs/notes/swe/SA-180.md：補寫 swe-20261443 筆記（結果／根因／教訓）
- handoff/PR-163-done-platform.md、handoff/PR-186-review.md、handoff/SA-180-merge-platform.md、handoff/SA-180-verify-fail.md、docs/bootstrap/ommd-watch.md：還原至 main 內容，移除 PR diff 中的非本任務異動
- SA-180 實作檔（先前提交保留）：crates/oh-my-moda-agent/src/classifier.rs（新增）、lib.rs、loop_.rs、loop_/tests.rs、slash_commands.rs、oh-my-moda-cli/src/args.rs、main.rs、oh-my-moda-config/src/settings.rs、docs/auto-mode-classifier.md

## 驗收條件
- cargo check --workspace --tests：無錯誤（已通過）
- cargo test --workspace --no-fail-fast：全部通過，0 failed（已通過）
- 分支 diff 僅含 SA-180 相關檔，不含 handoff/ 與無關 docs 異動（已以 `git diff main HEAD --stat` 確認）
- Auto mode 分類器不限 Claude 模型；失敗 fail-closed；錯誤訊息含模型名＋失敗類別＋指引；/status 顯示分類器模型；--debug-file 可稽核（REQ-180 FR-180-01～12）
