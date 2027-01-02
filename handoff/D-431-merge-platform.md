**Task ID:** D-431
**PR:** #1250 https://github.com/wusung/oh-my-moda/pull/1250
**分支：** D-431-swe-20263130
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-431-swe-20263130
**Head：** 09bc02c8a2abde2425b6cfd09f10dc61fde03e25
**標題：** D-431: 保護 shell 啟動檔不被沙箱內命令改寫
**開立：** task_pr.py 2027-01-02 19:15:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-431 安全：`allowWrite` 含家目錄時，沙箱內命令不得改寫或建立 shell 啟動檔（`.bashrc`、`.profile`、`.zshrc`…），僅信任來源明列該檔（路徑等於）才放行。

變更：
- 新增 `tool/sandbox/policy/startup.rs`：9 個啟動檔清單（字母序）與 `protected()`/`release` 判斷。
- `placeholder.rs` 新增 `Mark::BashLogin`/`Mark::BashProfile`，`MARKS` 與 `MAX_MARK` 64→256。
- `Policy::new` 經 `trusted_allow_write` 與 `listed.open` 判斷放行；`Context` 新增 `trusted_allow_write` 欄位。
- 單元測試 `policy/startup/tests.rs`（7 項）；整合測試 `crates/oh-my-moda-cli/tests/it/d431_shell_startup.rs`（`d431_`，4 項，真實 bwrap）。
- `docs/notes/swe/D-431.md`、`docs/usage.md`。

測試結果：`cargo test -p oh-my-moda-agent --lib sandbox::` 233 通過；`d431_` 整合測試 4 項通過；`module_lint` OK。

commit：09bc02c8a2
TASKPR OPEN
