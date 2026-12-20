**Task ID:** SA-090
**PR:** #395 https://github.com/wusung/oh-my-moda/pull/395
**分支：** SA-090-redo-swe-20261840
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-redo-swe-20261840
**Head：** dfcb72f7d9bf5f0295c161b4e9add8bda70b339f
**標題：** SA-090 修正：還原誤刪 handoff/docs，標記 client code 已併入 main 的無程式碼差異
**開立：** task_pr.py 2026-12-19 20:31:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-090（Redo，Medium，lead flow line）
分支：SA-090-redo-swe-20261840
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-090-redo-swe-20261840/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261837.md
REQ：docs/requirements/sa/REQ-079-setup-token-command.md（FR-079-01～05、NFR-079-01～03、AC-079-01～04）

**純文件：** 是

git log --oneline main..HEAD：
dfcb72f7d SA-090: 純文件修正，crates/ 無差異，不碰 handoff/

改了哪些檔與原因：
僅追加 docs/notes/swe/SA-090.md swe-20261840 筆記（結果／根因／教訓）。SA-090 client code（setup_token.rs、Commands::SetupToken 註冊、dispatch 分派、setup.rs build_model 以 load_setup_token() 作為 api_key 後援、auth/logout 併刪 token 檔）已於 PR #220（bdf2bf0e）／#246（b9a97635dafd）併入 main；本 branch 與 main crates/ 無程式碼差異，無程式碼可補。本次不改 handoff/（避免 task PR 不得改 handoff/ 規則），不改 crates/，純文件任務。

驗收條件（tests/acceptance/SA-090.sh）：
- AC-079-01：無訂閱下 `ommd setup-token` 回需訂閱錯誤且不產生 token 檔 — client 邏輯已就緒（subscription_active fail-closed）。
- AC-079-02：有訂閱下建立 ~/.ommd/token.json 權限 0600 並印出 token — client 邏輯已就緒。
- AC-079-03：非互動以 setup-token 呼叫 API 成功認證 — 需後端簽發長效 token，client 做 build_model 後援，屬後端相依。
- AC-079-04：撤銷後同一 token 401 — 需後端驗證與撤銷，client 做 auth logout 併刪 token 檔，屬後端相依。

本機驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 僅既知抖動（plugin::install、sa201；單獨重跑 pass）失敗，與本任務無關。

備註：本任務不合併、不直接執行 gh；merge-guard、CI、review 通過後由 pr-merge.sh 合併。AC-079-03/04 需取得有訂閱環境後由 QA 補驗。

## Reply
**作廢：** PR #393 依 lead 裁決（handoff/SA-090-redo-lead.md）作廢並關閉；SA-090 由 SA-090-redo-swe-20261847 從 main 重做。（coordinator 2026-12-20）
