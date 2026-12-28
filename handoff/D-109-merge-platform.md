**Task ID:** D-109
**PR:** #913 https://github.com/wusung/oh-my-moda/pull/913
**分支：** D-109-swe-20262541
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
**Head：** 6253dae53c917d0166d2729a437f562632230c3b
**標題：** D-109: 修復斷線保留（FR-168-28）與 module-lint 超標
**開立：** task_pr.py 2026-12-28 18:54:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-109: 修復斷線保留（FR-168-28）與 module-lint 超標

Task ID: D-109
分支: D-109-swe-20262541
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-20262549.md

git log --oneline main..HEAD:
6253dae53 D-109: 修復斷線保留（FR-168-28）與 module-lint 超標
73adad4b5 Merge branch 'main' into D-109-swe-20262541
285a4c81e D-109: 清理 merge 後殘留的 diff 標記並補 TransportError header_timeout 欄位
ab6fdc0ab D-109: merge main (resolve D-110 conflicts in interrupted.rs, retry.rs, cli tests/it/main.rs)
9c34f2cfb D-109: 修正斷線保留通知顯示與 CLI 驗收測試（FR-168-28，AC-168-35~39）
29395ec18 D-109: 補 agent 層測試與 docs/usage.md（FR-168-28，AC-168-37~39）
5bce34670 D-109: 修正 A（text_continues 區域變數、通知文字、record_assistant、未使用 import）
c5f08109c D-109: 修正 B1~B5（互動畫面、last_output、on_retry、help、錯誤吞掉）
d65a05527 D-109: 串流重送時清掉部分文字並顯示重新啟動（FR-168-27，AC-168-35~36）
231b6ff31 D-109: 部分文字後斷線可重送，僅連線中斷可重試（FR-168-34~36）
de16656b7 D-109: 收到 stop_reason 後中斷的回應視為完整（AC-168-40）

改動檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/preserved.rs (新): 從 loop_.rs 拆出斷線保留邏輯，符合單一函式 ≤100 行規範
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs: 調用 preserved 模組，縮短 run() 至 ~109 行
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/interrupted.rs: on_raw 僅輸出 message_start 里程碑，避免被放棄的 partial text 殘留 stdout
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/streaming.rs: generate_with_preserved 新增 emit_event 參數，run_streaming 縮短至 186 行
- oh-my-moda/crates/oh-my-moda-agent/tests/it/d109_fr168_28_preserve.rs: 修復 tool_use 索引（不同 content_block 不互相覆蓋），修復斷言 lock 雙重取得導致的 deadlock
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d109_fr168_28_preserve.rs: SSE stub 第一次請求加 content_block_stop（Started，不內部重試，走斷線保留）；修復 ac36/ac38
- scripts/module-baseline.json: 下修 loop_.rs::run 115→109, interactive.rs::interactive_loop 204→200
- oh-my-moda/docs/notes/swe/D-109.md: 追加 2026-12-28 修正輪結果

驗收條件:
- agent d109_fr168_28_preserve: 7 passed (ac34, ac37, ac38, ac39 x2, thinking_only, run_streaming_401)
- CLI d109_fr168_28_preserve: 6 passed (ac35, ac36 x2, ac38, ac39, redline)
- module-lint: MODULE-LINT OK
- 不跑 cargo test --workspace / cargo check --workspace（全套交給 CI，依 Lead 2026-12-28 18:16 指示）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**暫緩合併：** lead 2026-12-28：互動模式沒有顯示斷線通知，且 AC-168-35～38 的必要測試沒有驗到要求的行為，見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md。解除條件：修正後重推，lead 讀碼確認後由 lead 刪除本行。
