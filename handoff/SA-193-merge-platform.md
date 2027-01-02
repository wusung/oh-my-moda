**Task ID:** SA-193
**PR:** #1233 https://github.com/wusung/oh-my-moda/pull/1233
**分支：** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**Head：** e53332beffe819ed7db9aa416a8553a2753afd65
**標題：** SA-193: WebFetch 直接模式與 domain 權限（修正 review-fail 與 CI lint）
**開立：** task_pr.py 2027-01-02 10:33:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-193
**分支:** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md

`git log --oneline main..HEAD`:
eb20e96198 SA-193: 修正 WebFetch review-fail（fetch 流式截斷、URL 淨化、HTML 邊界、text/answer、可重試、Accept 標頭）
d3bd1f7317 Merge branch 'main' into SA-193-swe-20263045
ee233c253e SA-193: 修正 WebFetch 錯誤洩漏 URL、串流截斷與 HTML 邊界缺陷
cd816df8b8 SA-193: WebFetch 直接模式與 domain 權限

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch.rs: fetch() 改為串流讀取並於 10 MB 上限處截斷（不再 bytes() 讀整體 body）；錯誤訊息與日誌經 URL 淨化，不洩漏 userinfo 密碼與查詢字串；remove_tag_block 非境界分支把前置文字寫入輸出，修復 `<script\r` 與 `<style-x>` 漏入純文字；utf8_boundary 改為 O(1) 避免 CPU 卡死；跨主機 redirect 回傳前清掉 userinfo 保留 query；移除重複的 `answer` 欄位，僅保留 `text`；逾時/連線錯誤附加可重試標記；請求送出 `Accept` 標頭；fetch() 拆為子函式 `convert_and_truncate` 以符合函式 100 行上限。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch/tests.rs: 新增單元測試（非境界標籤不丟文字、redirect 清 userinfo、連線錯誤可重試）。
- oh-my-moda/crates/oh-my-moda-agent/tests/it/sa193_webfetch_direct.rs: 新增整合測試（isolated!()、bypassPermissions deny、domain allow、跨主機 redirect 到 deny 網域）。
- oh-my-moda/docs/usage.md: 文件化 WebFetch 拒絕 userinfo 網址（AC-193-04）。
- oh-my-moda/docs/notes/swe/SA-193.md: 補 2027-01-02 swe-20263058 筆記（退回項目、根因、教訓）。

驗收條件:
- AC-193-01: WebFetch(url, prompt) 回傳含答案的字串，via=direct（sa193_direct_fetch_returns_fields）。
- AC-193-02: deny domain 呼叫被拒且未發出請求（sa193_deny_domain_no_connection，stub server 連線數為 0；bypassPermissions 下同樣拒絕：sa193_deny_domain_bypass_permissions_still_denied）。
- AC-193-03: CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒（sa193_disabled_env_var，isolated!()）。
- AC-193-04: file:///etc/passwd 拒絕；userinfo URL 拒絕（sa193_file_url_rejected、sa193_userinfo_url_rejected；錯誤不洩漏密碼/查詢字串）。
- AC-193-05: text/markdown 直接使用，不跑 HTML 轉換（sa193_markdown_passed_through；text 與 answer 只留一份）。
- 快速測試: QUICK PASS（oh-my-moda-agent sa193_ 13 passed）。
- module_lint: MODULE-LINT OK。

取捨說明（條文與現有實作衝突）:
- SA-355 c-2a（換主機不跟隨，回傳 redirect URL）與 FR-193-02（redirect 上限 5 次）並存：同主機內最多跟隨 5 次；換主機時回傳 redirect URL 由模型重新呼叫，每個 redirect URL 重新驗證 scheme 與 domain deny 規則。
- 跨主機 redirect 回傳前清掉 userinfo（帳號/密碼），保留 query 字串（安全條件）。

本次修正與原因: PR #1233 lead 審查未通過（review-fail + CI lint FAIL），七項缺陷全部處理：fetch() 一次讀入整體 body；錯誤訊息洩漏完整 URL（userinfo/查詢字串）；docs/usage.md 未文件化 userinfo 拒絕；remove_tag_block 對 `<script\r` 與 `<style-x>` 失效導致標籤與腳本內容混入純文字；text/answer 重複回傳頁面全文；缺可重試標記與 Accept 標頭；測試缺 isolated!() 與域允許/拒絕的 bypassPermissions 分支。

暫緩合併：lead 審查不通過，現已重新提交重新 review。

**暫緩合併：** lead 審查不通過，見 SA-193-swe-20263045.md 最後一節（2027-01-02）
