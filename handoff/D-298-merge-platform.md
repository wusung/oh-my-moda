**Task ID:** D-298
**PR:** #855 https://github.com/wusung/oh-my-moda/pull/855
**分支：** D-298-swe-20262482
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-298-swe-20262482
**Head：** 529c2eae0b79544b70da8575f5bf91da98b13710
**標題：** D-298: d252 while_asking 高負載不穩定的根因修正
**開立：** task_pr.py 2026-12-26 18:54:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 根因（測試端）
`d252_resize::while_asking` 在退格後以固定 700 ms 等待再送出 `1`。產品端的草稿冷卻為 500 ms（`crates/oh-my-moda-ui/src/stdin_gate/menu.rs` `COOLDOWN`），從程式真正清空草稿時起算。測試只保證「送出後 700 ms」，未保證清空已發生；若程式晚於約 200 ms 處理退格，`1` 會被當成草稿，選單不回答，`wait_done` 逾時。

機制驗證：暫時改為 300 ms，5/5 失敗，訊息「等不到第 1 個回合完成」。

## 修正
- 退格後等畫面輸入列為 `❯`（清空已被程式處理），再等 500 ms。
- 觀察時刻不早於清空時刻，500 ms 必定涵蓋冷卻。等待總長由 700 ms 降為約 500 ms。
- 未放寬任何期待值、未加 `#[ignore]`、未改其他斷言。`while_idle` 無此等待，未改。

## 實測（`while_asking` 各 20 次，同一測試執行檔）
- 修正前：低負載 20/20 PASS；約 50 負載 20/20 PASS；約 105 負載 20/20 PASS。
- 修正後：低負載（load1 約 8–10）20/20 PASS；約 105 負載 20/20 PASS。
- 未能在本機重現 chat 報告的失敗（5/40）；未能證實其根因即為此競態，只能確認這是會被負載放大的測試時序假設。

## 驗證
- `cargo check --workspace --tests`：`Finished dev profile … in 2m 02s`，`EXIT 0`，error 0 行。
- `cargo test --workspace --no-fail-fast`：`EXIT 0`，0 個 FAILED，359 個 `test result: ok`；`stdin_gate::tests::terminal::child` 的 panic 為測試刻意產生。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #855 b85010d49a69611075f7428ca04d4a9ba51eace4（pr_merge.py）
