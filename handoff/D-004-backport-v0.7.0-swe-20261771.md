**Task ID:** D-004-backport-v0.7.0-swe-20261771
**From:** triage
**To:** swe-20261771
**Assignee:** swe-20261771
**Background:** RELEASE-fail v0.7.0-rc.5 卡出版：CI run 50362825164（release/v0.7.0 @ 43046555f）CI FAIL，build-test failure 於 `instance::test_start_instance_fixed_label_fake_herdr`（`oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`），且 lint failure。測試由 **D-004**（Merge pull request #350 from wusung/D-004-swe-20261764）引入，改寫 `instance.rs`（`list_instances`）與 `tests/instance.rs`（加入 fake herdr 測試、取消 `#[ignore]`）。D-004 已 cherry-pick 到 release/v0.7.0 但尚未合入 main。backport 分支 `D-004-backport-v0.7.0` 已建立（head 236be0e5b，等於 release/v0.7.0 HEAD 於 D-004/SA-093 合併前），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-004-backport-v0.7.0/oh-my-moda`。需在該 worktree 內修正 `test_start_instance_fixed_label_fake_herdr` 建測失敗（以及與同一程式碼相關的 lint failure），並 commit。完成後由 lead/triage 執行 `backport-register.sh --seal D-004-backport-v0.7.0`，release.sh 下一輪合併進 release/v0.7.0 解除 v0.7.0-rc.5 出版阻斷。
**Scope:** 僅在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-004-backport-v0.7.0/oh-my-moda` 內，只修 D-004 相關的 `instance.rs` / `tests/instance.rs` 建測與 lint 問題；不改 `.github/`、`scripts/`；不合併 main；不寫合併單。
**Acceptance Criteria:** worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（以 CI 為最終判定）；`git status --short` 乾淨；已 commit；可由 `backport-register.sh --seal D-004-backport-v0.7.0` 接受。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-004-backport-v0.7.0/oh-my-moda`，分支 `D-004-backport-v0.7.0`
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/D-004-backport-v0.7.0/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/instance.rs` 與 `/home/ubuntu/Workspace/oh-my-moda-wt/D-004-backport-v0.7.0/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`，了解 D-004 的改動與 failing test。
2. 在 worktree 內套用 D-004 的程式碼變更（instance.rs `list_instances` 重構、tests/instance.rs fake herdr 測試），使 worktree 狀態等於 release/v0.7.0 @ 43046555f 的 D-004 相關內容。
3. 修正 `test_start_instance_fixed_label_fake_herdr` 建測失敗（根因可能為 fake herdr PATH 設定、test 平行執行、或 `start_instance` 對 `pane get`/`pane run` 的假設），使測試在 fake herdr 下可穩定通過。
4. 修正與 D-004 程式碼相關的 lint failure（如有）。
5. 在 worktree 的 oh-my-moda/ 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，確認通過，貼真實輸出。
6. `git add` 並 `git commit -m "D-004: 修正 instance 建測失敗..." -- <檔案…>`，貼 `git log -1` 與 `git status --short` 真實輸出，確認工作樹乾淨。
7. 完成後由 lead/triage 執行 `backport-register.sh --seal D-004-backport-v0.7.0`。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼，此單由 swe 執行；不要 prompt 自己；不送 coordinator。
