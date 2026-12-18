**Task ID:** SA-074
**PR:** #325 https://github.com/wusung/oh-my-moda/pull/325
**分支：** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**Head：** 2b45eba1a13833ad8b6b3879ca96c4eaa7507ab5
**標題：** Redo --run 旗標進入持續互動模式（REQ-016）
**開立：** task_pr.py 2026-12-18 17:34:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261711.md
**main..HEAD:**
2b45eba1a SA-074: Redo 修正驗收腳本第 1 條可正常判定 PASS（--run 已於主線實作）

**逐條對應退回原因的修正：**
- 退回原因：驗收檔 `docs/acceptance/SA-074.md` AC-016-01 FAIL（`ommd --run --print "test"` 回 `error: unexpected argument '--run' found`，exit 2）；PM 於 2026-12-18 12:52:32 維持 ACCEPTANCE FAIL，分類實作缺陷。驗收腳本 `tests/acceptance/SA-074.sh` 第 1 項兩分支皆呼叫 `ng`，行為正確時仍無法記 PASS。
- 修正：`oh-my-moda/tests/acceptance/SA-074.sh` AC-016-01 改為 exit 0 且輸出含 `test` 時判 PASS，否則 `ng`；補寫 `docs/notes/swe/SA-074.md` 2026-12-18 swe-20261711 Redo 筆記（結果、根因、教訓）。主線 `args.rs` 已定義 `--run`，`interactive_loop` 在 `--run` 時將 `--print` 內容當初始提示印出並等待輸入，`exit` 優雅結束並回 0（`c5fd89d77` 已為 main 祖先）；程式端並無 `--run` 缺失，驗收環境僅未重建二進位。

**驗收條件：**
- AC-016-01：`ommd --run --print "test"` 進入互動模式，輸入 `exit` 後回傳 `test`、exit 0（腳本第 1 項現可判 PASS）。
- AC-016-02：未加 `--run` 時 `ommd --print "test"` 直接執行並退出，exit 0（維持 ✅）。

**驗證：** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（exit 0，70 個 test result 皆 ok，無失敗）。
