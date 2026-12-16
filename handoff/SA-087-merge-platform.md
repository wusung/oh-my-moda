**Task ID:** SA-087
**PR:** #214 https://github.com/wusung/oh-my-moda/pull/214
**分支：** SA-087-swe-20261506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506
**Head：** a2afcd7d4f459889af9e9c1894f2de6212a48097
**標題：** SA-087：修正 module_lint settings.rs 超基準並重推 auto-mode task PR
**開立：** task_pr.py 2026-12-16 21:34:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-087
**分支:** SA-087-swe-20261506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506/oh-my-moda

## 本次修正（2026-12-16 swe-20261517）

CI run 49804790465（head f42f487c）job=lint FAIL；該 head 在本地 worktree 無法再現：
- module_lint（`--repo <worktree> --base main`）：`MODULE-LINT OK 191`
- `crates/oh-my-moda-config/src/settings.rs`：1531 行 ≤ 基準 1531，無新違規、未調高基準
- `cargo check --workspace --tests`：0 error
- `cargo test --workspace --no-fail-fast`：703 passed / 0 failed

未改任何程式碼（前輪 f42f487c 已移除零語義空白並以 `--write-baseline` 下修 baseline：settings.rs 1533→1531，default.rs::run 289→287）。僅補交交接筆記 `oh-my-moda/docs/notes/swe/SA-087.md` `## 2026-12-16 swe-20261517` 節（結果／根因／教訓）。

本次 commit（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506 log --oneline main..HEAD`）：
- a2afcd7d SA-087: 本地重驗 module_lint 與測試皆通過，補交 2026-12-16 swe-20261517 筆記
- f42f487c SA-087: 修正 module_lint：settings.rs 超基準 6 行，移除空白並下修 baseline
- fdcc94c5 SA-087: 修復 module_lint 超標：將 auto_mode 類型獨立至 auto_mode.rs
- 50f1235f SA-087: 實作 auto-mode 子命令群組（config/defaults/critique/reset）

驗收條件（AC-067-01 ~ AC-067-05，不變）：
- AC-067-01：未設定 autoMode 時，config 輸出與 defaults 等價
- AC-067-02：加入自訂 allow 規則後 config 顯示自訂值；reset -y 後 config 與 defaults 完全相同
- AC-067-03：defaults --label "bash" 僅輸出 label 以 bash 開頭（不分大小寫）的規則
- AC-067-04：reset 無 -y 在非互動環境拒絕並提示需要確認
- AC-067-05：無 autoMode 區段時 reset -y 退出碼 0，設定檔內容不變

🤖 Generated with [Claude Code](https://claude.com/claude-code)
