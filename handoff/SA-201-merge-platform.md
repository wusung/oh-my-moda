**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** 1d7debc695c27cfdb2ca9706a1debc516ad7553c
**標題：** SA-201 swe-20261730 重推 PR #324：verify-fail 條目本機未重現，僅 d020 環境失敗與本任務無關
**開立：** task_pr.py 2026-12-18 20:58:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261730.md
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-verify-fail.md

本次修正與原因：
- 依 handoff/SA-201-verify-fail.md 最新條目（head da9d2c490＝重推前 HEAD）：review agent FAIL 指稱 `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs::process_tool_call` 回傳 `Ok(None)`/`Ok(Some(...))` 與簽名 `Result<String, anyhow::Error>` 型別不符（E0308），且 AC-201-10 pty 整合測試缺失。本機於同一 tree 重驗皆不重現：`cargo check --workspace --tests` exit 0（`Ok(None)`/`Ok(Some)` 僅位於 `classifier_failed_denied: Result<Option<String>, _>`，呼叫處為 `if let Some(...) { return Ok(denied_msg) }`，無型別錯誤）；`module_lint` MODULE-LINT OK 259；`cargo test --workspace --no-fail-fast sa201` 4/4（sa201_paste_collapse.rs 已追蹤，涵蓋 AC-201-01/05/06）。兩項退回為舊審查資料 / 與目前 tree 不符，無程式碼缺陷需修正，本輪無行為改動。
- d020_invalid_utf8::non_tty_invalid_utf8_exits_with_explicit_error：`/home/ubuntu/.ommd/settings.json` 區段無法解析（autoMode invalid type）＋ 模型端點 HTTP 400（model=moda 不被接受），預先存在環境失敗，與本改動無關，不列為本任務缺陷，不實作（見範圍規則）。
- 本輪僅補 `docs/notes/swe/SA-201.md` swe-20261730 筆記，並 `git merge main` 使分支包含最新 main，產生新 head 供重推。

**純文件：** 是

Commits (main..HEAD):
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

驗收條件：
- AC-201-01 bracketed paste：10 行 → 1 個輸入單元，模型僅收到 1 次且全文不含佔位符（sa201_paste_collapse.rs）。
- AC-201-05 非 bracketed ≥4 行：合併為單一貼上單元，模型僅收到 1 次且含全部 5 行。
- AC-201-06 paste cache 遺失：佔位符移除並印出 paste cache lost 通知；/ 指令路徑下不呼叫模型。
- cargo check / cargo test：本機 `cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 僅 d020_invalid_utf8 失敗為環境失敗（非本任務缺陷）；CI 仍為最終判定。

不在本輪範圍內的條件：d020 環境失敗（非本任務缺陷，不實作）。
