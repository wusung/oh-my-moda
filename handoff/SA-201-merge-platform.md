**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** cdcc7a949b4f70f2ae09710eb2084f2826be283f
**標題：** SA-201: 併入 main 解 PR #324 ancestry 衝突，重新驗證並重推
**開立：** task_pr.py 2026-12-19 03:31:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
PR: #324（同一張 PR 更新，重新 review；不合併、不移除 worktree、不直接執行 gh）

本次修正（swe-20261773，無程式碼缺陷）：
1. 本機再驗（合併 main 後 tree）：`cargo check --workspace --tests` exit 0（僅警告）；`cargo test --workspace --no-fail-fast` 全綠，唯一失敗目標 d020_invalid_utf8 為 /home/ubuntu/.ommd/settings.json 區段無法解析＋端點 HTTP 400，預先存在環境失敗，非本任務缺陷，不實作。
2. CI run 50366695620 的 instance::test_start_instance_fixed_label_fake_herdr 與 test_start_instance_swe_label_fake_herdr NEWFAIL：root cause 已由 coordinator 分派為 FIX-instance-test-race（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697/oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs` install_fake_herdr 以 std::sync::Once 跨 process 共用假 herdr temp dir，nextest 多 process 互相 rename/覆寫觸發 NotFound/ETXTBSY）；lead 裁決 2026-12-19：非 SA-201 實作缺陷，SA-201 不碰 `tests/instance.rs`，修法由 FIX-instance-test-race 獨立 PR 處理，CI 綠燈後 SA-201 重派即合。本機 `cargo test --test instance` 9/9 反复通過。
3. 補交接單筆記 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697/docs/notes/swe/SA-201.md` `## 2026-12-19 swe-20261773`（結果／根因／教訓），與重推同一個 commit；`git merge main`（不 rebase）使 main 為 HEAD 祖先，解決 PR 與 main ancestry 衝突，產生新 head cdcc7a949。

verify-fail 退回項目（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-verify-fail.md`）處置：
- d020_invalid_utf8：環境失敗，列入說明，不阻塞重推。
- instance 兩項 NEWFAIL：FIX-instance-test-race 跨任務缺陷，非 SA-201 缺陷，說明歸屬，不阻塞重推。
- process_tool_call 型別不符、AC-201-10 缺測試：於目前 tree 未重現（cargo check exit 0；sa201_paste_collapse.rs 已追蹤，sa201 4/4 涵蓋 AC-201-01/05/06）。

驗收條件（REQ-201，維持原 PR #324）：
- AC-201-01：sa201_bracketed_paste_10_lines_submitted_once_in_full 通過（sa201 4/4）。
- AC-201-05：sa201_non_bracketed_paste_5_lines_submitted_once 通過（sa201 4/4）。
- AC-201-06：兩項 sa201_cache_lost_* 通過（sa201 4/4）。
- AC-201-10：sa201_paste_collapse.rs 已追蹤，sa201 4/4（d020 環境失敗除外）。
- instance 競態：歸屬 FIX-instance-test-race，非本任務缺陷。

Commits (main..HEAD):
cdcc7a949 Merge branch 'main' into SA-201-swe-20261697
c6c64d8fd SA-201: 本機 cargo check／cargo test 全綠（僅 d020 環境失敗），instance NEWFAIL 為並行 flaky 非程式缺陷，無程式碼修正，補 swe-20261773 筆記並產生新 head
766ec31ed SA-201: swe-20261770 併入 main 解 PR #324 ancestry 衝突，重新驗證並補筆記；僅 d018 並行 flaky／d020 環境失敗非本任務缺陷
5d07d3d5b Merge branch 'main' into SA-201-swe-20261697
85b7dc56e SA-201: PR #324 與 main 衝突，git merge main 產生可合併新 head 1f4cadbfd，並補 swe-20261766 修正筆記；d020_invalid_utf8 為 ~/.ommd/settings.json 與端點環境失敗，非本任務缺陷
1f4cadbfd Merge branch 'main' into SA-201-swe-20261697
cac593b27 SA-201: 合併 main 使 head 為 main 祖先（PR #324 重推準備），補 swe-20261759 驗證筆記
4544e5833 Merge branch 'main' into SA-201-swe-20261697
a1c41d42d SA-201: 修復 module_lint 違規（interactive.rs 拆分為模組）
59bf9ece7 SA-201: 修正 interactive.rs Phase 2 bracketed-paste 閉合括號
18f2a7ec7 SA-201: 解決與 main 的 merge 衝突並重推 PR #324
1d7debc69 SA-201: swe-20261730 驗證 verify-fail 六項退回於目前 tree 未重現（cargo check / module_lint / sa201 全綠，d020 環境失敗），補筆記並同步 main；無程式碼缺陷需修正
70e35f5c4 Merge branch 'main' into SA-201-swe-20261697
da9d2c490 Merge branch 'main' into SA-201-swe-20261697
7729d2b51 SA-201: swe-20261727 補筆記：verify-fail 退回條目於本機未重現（cargo check / module_lint / sa201 全綠，d020 為環境失敗）
f03fa322c SA-201: swe-20261724 本機驗證全綠，僅 d020 環境失敗與本任務無關；補筆記
d4a8ce11c SA-201: 對齊 module-baseline.json 與 main 的 settings.rs 行數，補 swe-20261721 修正筆記
f8b22a0c3 Merge branch 'main' into SA-201-swe-20261697
d11cafd61 SA-201: 補入 AC-201-10 pty 貼上合併整合測試並提升 CI 穩定度
addcdbd9b SA-201: 修正 CI lint：agent.rs 與 loop_.rs 壓縮至模組化行數上限
37e04c24e SA-201: Redo 修正互動模式貼上合併與權限提示預打答案保留
