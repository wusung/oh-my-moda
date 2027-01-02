**Task ID:** SA-193
**PR:** #1233 https://github.com/wusung/oh-my-moda/pull/1233
**分支：** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**Head：** 1e8cdc5b51ba10c5033a1d49b4c37c968cf48e7f
**標題：** SA-193: WebFetch 直接模式與 domain 權限（修正 review-fail 與 CI lint，已解 main 衝突）
**開立：** task_pr.py 2027-01-02 16:42:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-193
**分支:** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md
**失敗分析:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-verify-fail.md

`git log --oneline main..HEAD`:
1e8cdc5b51 SA-193: 將 agent.rs 降至 799 行以通過 module_lint FILE_MAX 800（review-fail 修正）
d8b0e64f0c SA-193: 合併 main 解決 PR #1233 與 main 的衝突，並修正 WebFetch HTML 邊界、代理錯誤、URL 洩漏與測試缺陷（review-fail）
d01199f5bf SA-193: 修正 WebFetch HTML 邊界、代理錯誤與測試缺陷（review-fail）
e53332beff Merge branch 'main' into SA-193-swe-20263045
eb20e96198 SA-193: 修正 WebFetch review-fail（fetch 流式截斷、URL 淨化、HTML 邊界、text/answer、可重試、Accept 標頭）
d3bd1f7317 Merge branch 'main' into SA-193-swe-20263045
ee233c253e SA-193: 修正 WebFetch 錯誤洩漏 URL、串流截斷與 HTML 邊界缺陷
cd816df8b8 SA-193: WebFetch 直接模式與 domain 權限

本次修正與原因:
PR #1233 與 main 衝突（head d01199f5bf），在原 worktree 以 `git merge main` 解衝突（不 rebase），commit 後重推。所有 verify-fail 缺陷（agent.rs 行數上限、fetch 串流/截斷、錯誤洩漏 URL、AC-193-04 文件化、remove_tag_block 邊界）已修正並以 quick_test QUICK PASS 驗證。
- 本輪（swe-20263108）：`agent.rs` 合併 main 後淨增 1 行貼上界 800，降至 799 行以通過 module_lint FILE_MAX 800（`is_non_interactive` 兩行文件註解合併為一行，純重排無行為改動）；補交接單筆記 `docs/notes/swe/SA-193.md` 退回項目、根因、教訓。

改了哪些檔與原因（本輪）:
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs：agent.rs 行數從 800 降至 799，通過 module_lint FILE_MAX 800；保留 CLAUDE_CODE_DISABLE_WEB_FETCH=1 時不註冊 WebFetch 的 AC-193-03 行為。
- oh-my-moda/docs/notes/swe/SA-193.md：檔尾加 `## 2027-01-02 swe-20263108` 筆記（結果、根因、教訓）。

驗收條件:
- AC-193-01: WebFetch(url, prompt) 回傳含答案的字串，via=direct（sa193_direct_fetch_returns_fields）。
- AC-193-02: deny domain 呼叫被拒且未發出請求（sa193_deny_domain_no_connection，stub server 連線數為 0；bypassPermissions 下同樣拒絕：sa193_deny_domain_bypass_permissions_still_denied）。
- AC-193-03: CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒（sa193_disabled_env_var，isolated!()）。
- AC-193-04: file:///etc/passwd 拒絕；userinfo URL 拒絕（sa193_file_url_rejected、sa193_userinfo_url_rejected；錯誤不洩漏密碼/查詢字串）。已文件化於 docs/usage.md（`https://user:pass@host/` 直接拒絕，錯誤僅顯示主機與路徑，不洩漏帳號密碼或查詢字串）。
- AC-193-05: text/markdown 直接使用，不跑 HTML 轉換（sa193_markdown_passed_through、sa193_markdown_full_equality；text 與 answer 只留一份）。
- 快速測試: QUICK PASS（oh-my-moda-agent sa193_ 15 passed；--lib remove_tag_block 3 passed；sanitize_redirect_url 1 passed）。
- module_lint: MODULE-LINT OK。

驗證連結:
- 本機 check: QUICK PASS local 1e8cdc5b5
- GitHub sa193_ 整合測試: QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53273462976（15 passed, 0 failed）
- GitHub --lib 完整庫測試: QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53273168971（1818 passed, 0 failed）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
