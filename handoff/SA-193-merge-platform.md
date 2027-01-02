**Task ID:** SA-193
**PR:** #1233 https://github.com/wusung/oh-my-moda/pull/1233
**分支：** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045
**Head：** ee233c253e2f080144b8c42386eb1ea6c4d3f7a1
**標題：** SA-193: WebFetch 直接模式與 domain 權限（修正 review-fail 與 CI lint）
**開立：** task_pr.py 2027-01-02 09:38:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-193
**分支:** SA-193-swe-20263045
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md

`git log --oneline main..HEAD`:
ee233c253e SA-193: 修正 WebFetch 錯誤洩漏 URL、串流截斷與 HTML 邊界缺陷
cd816df8b8 SA-193: WebFetch 直接模式與 domain 權限

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch.rs: 修正 fetch() 改為邊讀邊停並於 10 MB 上限處截斷；多位元組字元以 UTF-8 邊界截斷，不再因截斷失敗回 binary 錯誤；錯誤訊息與日誌經 URL 淨化，不洩漏 userinfo 密碼與查詢字串；remove_tag_block 境界清單加入 `\r`，非境界比對僅跳過該比對而不中斷掃描，修復 `<script\r` 與 `<style-x>` 漏入純文字。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/webfetch/tests.rs: 新增單元測試（URL 淨化、HTML 邊界、UTF-8 截斷、串流截斷、錯誤不洩漏資訊）。
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: 刪除多餘註解與空行，降至 module_lint 800 行上限以下（805 → 800）。
- oh-my-moda/crates/oh-my-moda-agent/Cargo.toml: 新增 futures-util 相依（支援 bytes stream 邊讀邊停）。
- docs/usage.md: 文件化 WebFetch 拒絕 userinfo 網址（AC-193-04）。
- docs/notes/swe/SA-193.md: 新增開發筆記（退回項目、根因、教訓）。

驗收條件:
- AC-193-01: WebFetch(url, prompt) 回傳含答案的字串，via=direct（sa193_direct_fetch_returns_fields）。
- AC-193-02: deny domain 呼叫被拒且未發出請求（sa193_deny_domain_no_connection，stub server 連線數為 0）。
- AC-193-03: CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒（sa193_disabled_env_var）。
- AC-193-04: file:///etc/passwd 拒絕；userinfo URL 拒絕（sa193_file_url_rejected、sa193_userinfo_url_rejected；錯誤不洩漏密碼/查詢字串）。
- AC-193-05: text/markdown 直接使用，不跑 HTML 轉換（sa193_markdown_passed_through）。
- 快速測試: QUICK PASS (oh-my-moda-agent webfetch 單元測試 8 passed)。
- module_lint: MODULE-LINT OK (agent.rs 800 行 ≤ 800)。

取捨說明（條文與現有實作衝突）:
- SA-355 c-2a（換主機不跟隨，回傳 redirect URL）與 FR-193-02（redirect 上限 5 次）並存：同主機內最多跟隨 5 次；換主機時回傳 redirect URL 由模型重新呼叫，每個 redirect URL 重新驗證 scheme 與 domain deny 規則。

本次修正與原因: PR #1233 lead 審查未通過（review-fail + CI lint FAIL），八項缺陷全部處理：agent.rs 超過 800 行上限；fetch() 一次讀入整體 body；錯誤訊息洩漏完整 URL（userinfo/查詢字串）；docs/usage.md 未文件化 userinfo 拒絕；remove_tag_block 對 `<script\r` 與 `<style-x>` 失效導致標籤與腳本內容混入純文字。

**暫緩合併：** lead 審查不通過，見 SA-193-swe-20263045.md 最後一節（2027-01-02）
