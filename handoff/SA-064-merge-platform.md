**Task ID:** SA-064
**PR:** #551 https://github.com/wusung/oh-my-moda/pull/551
**分支：** SA-064-swe-20262101
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262101
**Head：** c830b4b7137dfcec27f14c323f99fa0d3792b26e
**標題：** Redo AC-064-05 TTY Ctrl-C 取消攔截 SIGINT 並輸出取消訊息
**開立：** task_pr.py 2026-12-21 06:29:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-064 Redo（AC-064-05 TTY Ctrl-C 取消）

**Task ID:** SA-064
**分支:** SA-064-swe-20262101
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262101
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-064-swe-20262101.md
**主 tree hash:** git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h = 905d32c3b；AGENTS.md = 45 行
**git log --oneline main..HEAD:** c830b4b71 SA-064: Redo AC-064-05 TTY Ctrl-C 取消攔截 SIGINT 並輸出取消訊息

## 修正說明（逐條對應退回原因）

退回原因（docs/acceptance/SA-064.md 重驗 v0.9.0-rc.2，2026-12-20，PM 判定）：
- ❌ #5b AC-064-05（TTY 使用者取消）：登入讀金鑰時按 Ctrl-C，行程被 SIGINT 直接終止（exit 130）、**沒有任何輸出**，不符「輸出明確錯誤訊息」。PM 裁決：Ctrl-C 屬 AC-064-05「使用者取消」。
- ✅ #1～#5：無回歸，不動作。

Redo 範圍只限 Ctrl-C 取消路徑（依 PM 裁決）：
1. `crates/oh-my-moda-cli/src/commands/auth/login.rs` `read_secret_with_timeout` TTY 分支攔截 SIGINT（`libc::sigaction` 不設 SA_RESTART，讓阻塞的 read 被中斷）。
2. `with_echo_disabled` 已在 read 返回時還原終端回顯。
3. SIGINT 到達時回傳新增的 `ReadResult::Interrupted`；呼叫端輸出 `Error: 登入取消（Ctrl-C），未儲存任何憑證`，`process::exit(130)`，不寫入任何憑證檔。
4. 非 TTY 分支將 `ReadResult::Interrupted` 併入取消處理（exit 1），保持 pattern 穷举。
5. `docs/notes/swe/SA-064.md`：補 `## 2026-12-21 swe-20262101 Redo` 筆記（結果／根因／教訓）。

驗收條件對應：
- AC-064-05：TTY Ctrl-C 取消時輸出明確錯誤訊息、以 130 結束、不殘留半完成憑證檔。已以 python pty（160x40，回 CPR，看到金鑰提示後送 ^C）實測路徑（oh-my-moda/tests/acceptance/SA-064.sh #5b）。
- AC-064-01～04、非 TTY 取消：維持原行為，未修改。

## 驗證
- `cargo check --workspace --tests`：通過（Finished）。
- `cargo test -p oh-my-moda-cli --lib`：94 passed, 0 failed。（oh-my-moda-agent --lib 的 3 失敗為 env 依賴的 auth-source 測試，與本動作所在 crate 無關，視為預先存在。）

不合併、不移除 worktree、不直接執行 gh；推進器之後會關本 tab。
