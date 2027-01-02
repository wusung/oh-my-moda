**Task ID:** SA-193
**PR:** #1233 https://github.com/wusung/oh-my-moda/pull/1233
**分支：** SA-193-swe-20263045
**暫緩合併：** lead 審查不通過，見 SA-193-swe-20263045.md 最後一節（2027-01-02）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**Head：** cd816df8b88c6a9bf0103ed026213b1a76f99378
**標題：** SA-193: WebFetch 直接模式與 domain 權限
**開立：** task_pr.py 2027-01-02 07:56:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-193
**分支:** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md

`git log --oneline main..HEAD`:
cd816df8b8 SA-193: WebFetch 直接模式與 domain 權限

改了哪些檔與原因:
- crates/oh-my-moda-agent/src/tool/webfetch.rs: 重寫 WebFetch 工具，支援 {url, prompt} 輸入（直接模式，FR-193-01(b)），輸入驗證（僅 http/https、無 userinfo、redirect 上限 5、body 上限 10 MB 截斷並標註，FR-193-02）、內容協商（User-Agent Claude-User、Accept 偏好 markdown、text/markdown 直接採用、HTML→文字、二進位回錯誤，FR-193-03）、domain 權限（deny 優先，發出請求前檢查，redirect URL 重新驗證 scheme 與 domain 規則，FR-193-04）、逾時與結構化錯誤（預設 30 秒，非 2xx 回 status 與 final URL，FR-193-05）、結果欄位 {url, final_url, status, bytes, content_type, via=direct, text, answer，FR-193-07）。CLAUDE_CODE_DISABLE_WEB_FETCH=1 時不註冊／呼叫即拒（FR-193-04，AC-193-03）。日誌僅紀錄主機與路徑，不含 query 字串與憑證（安全條件）。
- crates/oh-my-moda-agent/src/agent.rs: WebFetchTool 註冊時傳入 Settings（用於 domain 權限規則檢查）；CLAUDE_CODE_DISABLE_WEB_FETCH=1 時不註冊 WebFetchTool。
- crates/oh-my-moda-agent/src/tool/webfetch/tests.rs: 更新 SA-355 測試斷言（欄位 content → text）。
- crates/oh-my-moda-agent/tests/it/sa193_webfetch_direct.rs: 新增 SA-193 整合測試（直接模式欄位、markdown 直通、HTML→文字、同主機 redirect、file:///userinfo 拒絕、deny domain 零連線、DISABLE 旗標）。
- crates/oh-my-moda-agent/tests/it/main.rs: 依字母序註冊 sa193_webfetch_direct 模組。
- crates/oh-my-moda-config/src/permission_rules/param.rs: 註冊 webfetch 的 prompt 欄位於參數規則欄位表（REQ-401 field_tables_cover_every_tool_schema）。

不做: WebSearch（FR-193-06／08～13，後續 PR）、web-fetch subagent（FR-193-06，後續 PR）。

驗收條件:
- AC-193-01: WebFetch(url, prompt) 回傳含答案的字串，via=direct（已測試：sa193_direct_fetch_returns_fields）。
- AC-193-02: deny domain 呼叫被拒且未發出請求（已測試：sa193_deny_domain_no_connection，stub server 連線數為 0）。
- AC-193-03: CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒（已測試：sa193_disabled_env_var）。
- AC-193-04: file:///etc/passwd 拒絕；userinfo URL 拒絕（已測試：sa193_file_url_rejected、sa193_userinfo_url_rejected）。
- AC-193-05: text/markdown 直接使用，不跑 HTML 轉換（已測試：sa193_markdown_passed_through）。
- 快速測試: QUICK PASS (oh-my-moda-agent sa193_ = 10 passed; --lib = 1759 passed, 0 failed)。
- module_lint: MODULE-LINT OK。

取捨說明（條文與現有實作衝突）:
- SA-355 c-2a（換主機不跟隨，回傳 redirect URL）與 FR-193-02（redirect 上限 5 次）並存：同主機內最多跟隨 5 次；換主機時回傳 redirect URL 由模型重新呼叫，每個 redirect URL 重新驗證 scheme 與 domain deny 規則。
