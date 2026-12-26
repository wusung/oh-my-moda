**Task ID:** D-220
**PR:** #844 https://github.com/wusung/oh-my-moda/pull/844
**分支：** D-220-swe-20262457
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-220-swe-20262457
**Head：** fc3cf35b9efab9bf4a54ecfdcab5bd93077cb567
**標題：** [D-220] D-220: 權限規則第二階段，含 find -exec 位置參數判定
**開立：** task_pr.py 2026-12-26 10:54:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-220

**分支：** D-220-swe-20262457
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-220-swe-20262457

## 本次修正（退回檔 handoff/D-220-verify-fail.md）

- 退回兩項缺口已由 a490b5869 修正：`mv d e && cat < e/link/f` 的 `<` 讀取現在套用 `linked`；迴圈、管線、背景執行時寫在後面的 `mv`／`ln` 也計入。
- 本輪只補筆記（docs/notes/swe/D-220.md，fc3cf35b9），未改程式碼。
- 退回兩項的回歸測試在 `tests/targets.rs` 的 `moved_links_are_not_followed_silently`，已包含退回檔的原命令。

## 驗證

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：355 個 test result 行全部 ok；無失敗（輸出 /tmp/d220-test.log）。

## 本分支 commits（main..HEAD）

```
fc3cf35b9 D-220: 退回項目補筆記（swe-20262464）
e7a618cae Merge remote-tracking branch 'origin/main' into D-220-swe-20262457
a490b5869 D-220: 剛建立的連結也適用 `<` 讀取、迴圈、管線與背景執行
97982e364 D-220: 不重複展開巢狀腳本；更新 acceptEdits 串接命令的預期
777882688 Merge remote-tracking branch 'origin/main' into D-220-swe-20262457
6ed278f8d D-220: 權限規則第二階段，含 find -exec 位置參數判定
```

## 驗收條件

見原 PR 說明（REQ-153 FR-153-33～38、AC-153-20～27）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
