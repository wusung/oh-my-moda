**Task ID:** D-199
**PR:** #825 https://github.com/wusung/oh-my-moda/pull/825
**分支：** D-199-swe-20262434
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434
**Head：** 888f554ff0c41e91269016987c569f3550447ecf
**標題：** [D-199] 工具執行中訊息在該批工具結束後送給模型
**開立：** task_pr.py 2026-12-26 03:27:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-199

**範圍：** REQ-308 FR-308-10、AC-308-11～15。工作中排入的一般訊息在工具批次全部結束後，隨工具結果送出（同一回合）；`run` 與 `run_streaming` 一致；`/`、`!` 命令不提前；訊息不影響權限判定。

**測試結果（本機）：**
- `cargo check --workspace --tests`：通過。
- `module_lint`：`MODULE-LINT OK 1029`。
- 新增 `crates/oh-my-moda-agent/tests/d199_mid_turn_messages.rs`（3 項）：通過。
- 併入 main 後重跑受影響的測試（agent、cli 單元測試與 d149、d198、d199、d215、d217、d236）：全部通過。

**本機固定失敗的 12 項（前次說明列為既有失敗）：** 不是不穩定測試，CI 上全部通過。原因是測試繼承了執行環境（`LESS=-R`、背景執行時忽略的 SIGINT），由 D-286 修正，與本 PR 無關。

**解衝突（2026-12-26）：** hook 的工作目錄取 main 的 `exec_cwd::current()`（D-284）；接線改為 `Agent::with_mid_turn_inbox`，`interactive_loop` 不增加行數，模組基準只下修。

**修正內容（測試）：** D-198 CLI 測試更新為 D-199 送達時序（固定底部區）；Plain 視圖維持回合結束送出（FR-308-09）。`enter_racing_a_prompt` 競態修正：等到請求實際含 racing 才斷言（300 次壓力測試通過）。

**退回修正（FR-201-04）：** 工作中送出的長貼上在畫面上整段顯示。現在與閒置時相同，摺疊為 `[Pasted text #N +M lines]`，編號共用；送給模型的仍是完整內容。新增 `long_paste_sent_mid_turn_is_folded_on_screen`。

**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-199-swe-20262434.md`

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**處理第 2 次 review 退回：** 換會話或離開的命令（`/clear`、`/reset`、`/new`、`/resume`、`/teleport`、`/exit`、`/quit`）之後排入的訊息不再提前送進目前的會話，等命令執行後才送（AC-308-06）；`/compact` 維持可越過（AC-308-12）。新增單元測試與 `message_after_clear_waits_for_the_new_session`。

**上次 CI 的 `l11_parallel_sessions_do_not_interfere` 失敗**：錯誤為 `failed to read …/commondir`，是已登錄的 D-261（git 同時進出 worktree 的競態），與本 PR 無關。

**已合入：** PR #825 8aa38458acfd209e3e5d5800bd7f4411f09bda12（pr_merge.py）
