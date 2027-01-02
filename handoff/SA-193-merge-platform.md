**Task ID:** SA-193
**PR:** #1233 https://github.com/wusung/oh-my-moda/pull/1233
**分支：** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**Head：** d01199f5bf26807f17a42411187db71e4560675b
**標題：** SA-193: WebFetch 直接模式與 domain 權限（修正 review-fail 與 CI lint）
**開立：** task_pr.py 2027-01-02 11:41:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-193
**分支:** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md

`git log --oneline main..HEAD`:
d01199f5bf SA-193: 修正 WebFetch HTML 邊界、代理錯誤與測試缺陷（review-fail）
e53332beff Merge branch 'main' into SA-193-swe-20263045
eb20e96198 SA-193: 修正 WebFetch review-fail（fetch 流式截斷、URL 淨化、HTML 邊界、text/answer、可重試、Accept 標頭）
d3bd1f7317 Merge branch 'main' into SA-193-swe-20263045
ee233c253e SA-193: 修正 WebFetch 錯誤洩漏 URL、串流截斷與 HTML 邊界缺陷
cd816df8b8 SA-193: WebFetch 直接模式與 domain 權限

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch.rs: remove_tag_block 非境界分支把 <tag 本身連同前置文字寫入輸出，不再丟掉 <style-x>；request_error 優先判斷 invalid_proxy，僅回報變數名與原因，不帶 URL、不重試（FR-193-05）。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch/tests.rs: 修正 sanitize_redirect_url 預期值（保留根路徑 /）；修正 remove_tag_block 非境界測試預期（保留 <style-x></style-x>）。
- oh-my-moda/crates/oh-my-moda-agent/tests/it/sa193_webfetch_direct.rs: 補 AC-193-05 markdown 全文相等（含換行與 HTML 標籤）、domain ask 測試。
- oh-my-moda/docs/notes/swe/SA-193.md: 補 2027-01-02 swe-20263068 筆記（退回項目、根因、教訓）。

驗收條件:
- AC-193-01: WebFetch(url, prompt) 回傳含答案的字串，via=direct（sa193_direct_fetch_returns_fields）。
- AC-193-02: deny domain 呼叫被拒且未發出請求（sa193_deny_domain_no_connection，stub server 連線數為 0；bypassPermissions 下同樣拒絕：sa193_deny_domain_bypass_permissions_still_denied）。
- AC-193-03: CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒（sa193_disabled_env_var，isolated!()）。
- AC-193-04: file:///etc/passwd 拒絕；userinfo URL 拒絕（sa193_file_url_rejected、sa193_userinfo_url_rejected；錯誤不洩漏密碼/查詢字串）。已文件化於 docs/usage.md。
- AC-193-05: text/markdown 直接使用，不跑 HTML 轉換（sa193_markdown_passed_through、sa193_markdown_full_equality；text 與 answer 只留一份）。
- 快速測試: QUICK PASS（oh-my-moda-agent sa193_ 15 passed；--lib 1768 passed）。
- module_lint: MODULE-LINT OK。

取捨說明（條文與現有實作衝突）:
- SA-355 c-2a（換主機不跟隨，回傳 redirect URL）與 FR-193-02（redirect 上限 5 次）並存：同主機內最多跟隨 5 次；換主機時回傳 redirect URL 由模型重新呼叫，每個 redirect URL 重新驗證 scheme 與 domain deny 規則。
- 跨主機 redirect 回傳前清掉 userinfo（帳號/密碼），保留 query 字串（安全條件）。

本次修正與原因: PR #1233 lead 審查再次退回（head e53332beff），五項缺陷處理：remove_tag_block 非境界分支丟掉 <tag 本身；sanitize_redirect_url("https://example.com/") 預期值錯誤；request_error 對代理網址無效錯誤未帶變數名；缺 AC-193-05 / AC-193-03 / domain ask 測試。以 task_pr.py open SA-193 重推，同一張 PR 更新、重新 review。

暫緩合併：lead 審查不通過，現已重新提交重新 review。

**暫緩合併：** lead 審查不通過，見 SA-193-swe-20263045.md 最後一節（2027-01-02）
