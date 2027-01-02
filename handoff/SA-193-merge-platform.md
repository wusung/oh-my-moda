**Task ID:** SA-193
**PR:** #1233 https://github.com/wusung/oh-my-moda/pull/1233
**分支：** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**Head：** d8b0e64f0c03a09775ce6f838e0ceb8b7400b235
**標題：** SA-193: WebFetch 直接模式與 domain 權限（修正 review-fail 與 CI lint，已解 main 衝突）
**開立：** task_pr.py 2027-01-02 15:48:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-193
**分支:** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md

`git log --oneline main..HEAD`:
d8b0e64f0c SA-193: 合併 main 解決 PR #1233 與 main 的衝突，並修正 WebFetch HTML 邊界、代理錯誤、URL 洩漏與測試缺陷（review-fail）
d01199f5bf SA-193: 修正 WebFetch HTML 邊界、代理錯誤與測試缺陷（review-fail）
e53332beff Merge branch 'main' into SA-193-swe-20263045
eb20e96198 SA-193: 修正 WebFetch review-fail（fetch 流式截斷、URL 淨化、HTML 邊界、text/answer、可重試、Accept 標頭）
d3bd1f7317 Merge branch 'main' into SA-193-swe-20263045
ee233c253e SA-193: 修正 WebFetch 錯誤洩漏 URL、串流截斷與 HTML 邊界缺陷
cd816df8b8 SA-193: WebFetch 直接模式與 domain 權限

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch.rs: 串流讀取並 10 MB 上限邊讀邊停（FR-193-02）；URL 淨化不洩漏 userinfo/查詢字串（安全條件）；remove_tag_block 非境界比對不中斷掃描、涵蓋 \r（FR-193-03）。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch/tests.rs: 修正 sanitize_redirect_url 與 remove_tag_block 非境界預期。
- oh-my-moda/crates/oh-my-moda-agent/tests/it/sa193_webfetch_direct.rs: 補 AC-193-05 markdown 全文相等（含換行與 HTML 標籤）、domain ask 測試。
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: 合併 main 衝突解決（保留 is_non_interactive 文件註解）；800 行 ≤ module_lint FILE_MAX 800。
- docs/notes/swe/SA-193.md: 補 2027-01-02 swe-20263097 筆記（退回項目、根因、教訓）。

驗收條件:
- AC-193-01: WebFetch(url, prompt) 回傳含答案的字串，via=direct（sa193_direct_fetch_returns_fields）。
- AC-193-02: deny domain 呼叫被拒且未發出請求（sa193_deny_domain_no_connection，stub server 連線數為 0；bypassPermissions 下同樣拒絕：sa193_deny_domain_bypass_permissions_still_denied）。
- AC-193-03: CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒（sa193_disabled_env_var，isolated!()）。
- AC-193-04: file:///etc/passwd 拒絕；userinfo URL 拒絕（sa193_file_url_rejected、sa193_userinfo_url_rejected；錯誤不洩漏密碼/查詢字串）。已文件化於 docs/usage.md。
- AC-193-05: text/markdown 直接使用，不跑 HTML 轉換（sa193_markdown_passed_through、sa193_markdown_full_equality；text 與 answer 只留一份）。
- 快速測試: QUICK PASS（oh-my-moda-agent sa193_ 15 passed；--lib remove_tag_block 3 passed；sanitize_redirect_url 1 passed）。
- module_lint: MODULE-LINT OK。

本次修正與原因: PR #1233 與 main 衝突（head d01199f5bf），在原 worktree 以 `git merge main` 解衝突（不 rebase），commit 後重推。所有 verify-fail 缺陷（agent.rs 行數上限、fetch 串流/截斷、錯誤洩漏 URL、AC-193-04 文件化、remove_tag_block 邊界）已修正並以 quick_test QUICK PASS 驗證。
