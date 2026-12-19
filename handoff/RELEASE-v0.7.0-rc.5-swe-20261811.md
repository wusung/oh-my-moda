**Task ID:** RELEASE-v0.7.0-rc.5（出版修正，派給 swe）
**From:** triage（wD:pF8）
**To:** swe-20261811
**Background:** 出版 v0.7.0-rc.5 失敗：SA-201 cherry-pick 021160249 到 release/v0.7.0 衝突（interactive.rs、setup.rs）。SA-201-backport-v0.7.0 backport 分支已建立並登記（從 v0.7.0-rc.4 基底 236be0e5b），工作樹乾淨，BPREG head 為 `-`（尚未 seal）。需在該 worktree 做讓本線恢復的最小修正並 commit，完成後 lead 執行 `backport-register.sh --seal SA-201-backport-v0.7.0`，release.sh 下一輪合併此 backport 分支到 release/v0.7.0，解除 v0.7.0-rc.5 出版阻斷。
**分支／worktree：** SA-201-backport-v0.7.0 ／ /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-backport-v0.7.0（已由 backport-register.sh SA-201 0.7.0 從 v0.7.0-rc.4 開，HEAD 236be0e5b）
**需求：** SA-201 修正預先輸入多行被誤併為貼上單元（d023 ac200_07、sa154 多行預輸入回歸），REQ-095 /copy 相關。SA-201 已合入 main（PR #373 merge commit 021160249），但 cherry-pick 到 release/v0.7.0 衝突。
**範圍規則：** 只做讓本線恢復的最小修正；不寫合併單、不合併 main；不改 `.github/`、`scripts/`（受保護路徑）；不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.7.0-rc.5-triage.md，了解出版阻斷背景。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-backport-v0.7.0 裡，手動套用 SA-201 的修正（interactive.rs、line_input.rs、docs/notes/swe/SA-201.md），解決 cherry-pick 衝突（interactive.rs、setup.rs）。只做讓本線恢復的最小修正。
4. 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit（訊息必含 Task ID；若有 docs/notes/swe/SA-201-backport-v0.7.0.md 筆記，與修正同一個 commit）。
5. 完成後由 lead 執行 `backport-register.sh --seal SA-201-backport-v0.7.0`（--allow-sensitive 若涉及受保護路徑），release.sh 下一輪合併此分支到 release/v0.7.0。
6. 只修本任務的問題；不合併、不直接執行 gh、不 prompt platform。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply
