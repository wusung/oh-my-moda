**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** 85b7dc56ed5e306e027d9085f0aa642bd913133e
**標題：** SA-201 重推 PR #324：git merge main 產生可合併新 head（d020 僅為環境失敗）
**開立：** task_pr.py 2026-12-19 02:20:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
派工單：handoff/SA-201-swe-20261766.md（本輪執行）
原失敗單：handoff/SA-201-verify-fail.md（針對 PR #324 head cac593b27）
PR 紀錄：handoff/SA-201-merge-platform.md

本次修正（重推 PR #324，同一張 PR 更新，重新 review；不合併、不移除 worktree、不直接執行 gh）：

1. 在 worktree 執行 `git merge main`（不 rebase）：main 已從 42d8db039 前進至 f390d22f1（合入 SA-095／SA-090／SA-096 等 PR），HEAD cac593b27 不再是 main 祖先，PR #324 與 main 衝突、GitHub 無法合併。合併後 main 為 HEAD 祖先，`main..HEAD` 僅剩本分支自有 commit；新 head 85b7dc56e（merge commit 1f4cadbfd + 筆記 commit 85b7dc56e）。
2. 補交接單筆記 docs/notes/swe/SA-201.md `## 2026-12-19 swe-20261766`，與修正同一個 commit。

verify-fail 退回項目及處置（handoff/SA-201-verify-fail.md）：
- review agent FAIL：宣稱 `loop_.rs::process_tool_call` 回傳 `Ok(None)`/`Ok(Some(...))` 與簽名 `Result<String, anyhow::Error>` 型別不符（E0308），`cargo check --workspace --tests` 不會通過。於目前 tree 未重現：`process_tool_call` 所有回傳為 `Ok(String)`/`Err`，`Ok(None)`/`Ok(Some)` 僅於 `classifier_failed_denied: Result<Option<String>, _>`，呼叫處 `return Ok(denied_msg: String)`；`cargo check --workspace --tests` exit 0。
- review agent FAIL：宣稱 AC-201-10 pty 整合測試缺失（diff 中無新增測試檔）。於目前 tree 未重現：`crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs` 已追蹤，`cargo test --workspace --no-fail-fast sa201` 4/4（AC-201-01/05/06 全綠）。
- 歷次 CI job=lint 失敗：既於既往 commit 修齊；`module_lint --base main`：MODULE-LINT OK 276。

本機驗證（2026-12-19，worktree 內 crates 專案）：
- cargo check --workspace --tests：exit 0（僅既有警告，無錯誤）
- module_lint --base main：MODULE-LINT OK 276
- cargo test --workspace --no-fail-fast：sa201 4/4；其餘全綠。唯一失敗 d020_invalid_utf8::non_tty_invalid_utf8_exits_with_explicit_error：stderr `settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule`，且端點 `127.0.0.1` 回 HTTP 400（`model=moda`）。為 /home/ubuntu/.ommd/settings.json 與模型端點的預先存在環境失敗，與本改動無關，不列為本任務缺陷，不實作（與既往筆記及 PR 說明一致）。

驗收條件（維持原 PR #324，REQ-201）：
- AC-201-01：bracketed paste 10 行 → 模型僅收到 1 次且全文不含 `[Pasted text`（sa201_bracketed_paste_10_lines_submitted_once_in_full 通過）。
- AC-201-05：非 bracketed ≥5 行資料塊 → 僅提交 1 次且含全部 5 行（sa201_non_bracketed_paste_5_lines_submitted_once 通過）。
- AC-201-06：paste cache 遺失 → 佔位符移除並印出 paste cache lost 通知；`/` 指令路徑下不呼叫模型（兩項 sa201_cache_lost_* 通過）。
- AC-201-10：`cargo test --workspace` 全綠（d020 環境失敗除外，詳上述）、新增 pty 整合測試覆蓋 AC-01/05/06（sa201_paste_collapse.rs 已追蹤）。

Commits (main..HEAD):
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
7729d2b51 SA-201: swe-20261727 補筆記：verify-fail 退回條目於目前 tree 未重現（cargo check / module_lint / sa201 全綠，d020 為環境失敗）
f03fa322c SA-201: swe-20261724 本機驗證全綠，僅 d020 環境失敗與本任務無關；補筆記
d4a8ce11c SA-201: 對齊 module-baseline.json 與 main 的 settings.rs 行數，補 swe-20261721 修正筆記
f8b22a0c3 Merge branch 'main' into SA-201-swe-20261697
d11cafd61 SA-201: 補入 AC-201-10 pty 貼上合併整合測試並提升 CI 穩定度
addcdbd9b SA-201: 修正 CI lint：agent.rs 與 loop_.rs 壓縮至模組化行數上限
37e04c24e SA-201: Redo 修正互動模式貼上合併與權限提示預打答案保留

本輪不另行實作的條件：d020 環境失敗（非本任務缺陷，見上述）；屬於其他任務／阻塞於其他 REQ／等其他任務部署後補驗的條件（不實作，依退回檔範圍規則）。
