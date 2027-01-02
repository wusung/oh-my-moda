**Task ID:** PR-1233-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-193 的 PR #1233（swe 分支 `SA-193-swe-20263045`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d01199f5bf26807f17a42411187db71e4560675b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-193 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/PR.diff | 875／64 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d01199f5bf26807f17a42411187db71e4560675b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1233-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d01199f5bf26807f17a42411187db71e4560675b
**Review：** PASS

SA-193：靜態審查通過。全部 AC-193-01～05 已有對應測試與實作：via=direct 與頁面欄位（sa193_direct_fetch_returns_fields）；deny domain 在 bypassPermissions 下亦拒絕且零連線（sa193_deny_domain_no_connection / sa193_deny_domain_bypass_permissions_still_denied）；CLAUDE_CODE_DISABLE_WEB_FETCH=1 呼叫即拒並以 isolated! 隔離（sa193_disabled_env_var），且 agent.rs 在旗標開啟時不註冊 WebFetch（AC-193-03 工具不註冊）；file:// 與 userinfo URL 被 validate_url 在發請求前拒絕，錯誤訊息經 sanitize_url_for_error 後不帶密碼/查詢字串（sa193_file_url_rejected / sa193_userinfo_url_rejected / fetch_error_does_not_leak_userinfo_or_query），docs/usage.md 已文件化（AC-193-04）；text/markdown 直接通過並與原始內容位元組全等，僅回傳 text 一份、無重複 answer（sa193_markdown_passed_through / sa193_markdown_full_equality，AC-193-05）。FR-193-02 輸入驗證、同主機最多 5 次 redirect、10 MB 體上限截斷並標註；FR-193-03 User-Agent: Claude-User/<版本> 與 Accept 協商、markdown 直傳／HTML→文字、二進位回錯誤；FR-193-04 deny 優先於請求之前、換主機 redirect 回傳並重新驗證 scheme／domain、回傳 URL 前清 userinfo 保留 query；FR-193-05 30 秒逾時、非 2xx 結構化錯誤（含 final URL，經淨化）、連線/逾時標 Retryable；FR-193-07 結果欄位 {url, final_url, status, bytes, via, content_type} 與 debug log 僅紀錄主機＋路徑。五輪之前退回的缺陷（remove_tag_block 非境界比對斷掃描／丟 tag、sanitize_redirect_url 根路徑預期錯誤、request_error 代理錯誤未優先回報變數名、缺 AC-193-03/05 與 domain ask 測試）皆在本 diff 修正。所有引用外部 API（evaluate_rules/RuleDecision、tls::client_builder/invalid_proxy/connection_hint/ca_hint、PermissionMode/Settings、WebFetchTool 匯出、reqwest stream 功能、tests/it/isolated.rs 的 isolated! 宏、Cargo.toml 新增 futures-util）皆已逐一確認存在；checks.md 自動檢查無 crates/ 外 .rs、無巢狀目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動，亦無資源／策略路徑（pr_policy.py 未觸及，PASS 後即由 platform 腳本 merge commit 合入，無須改由使用者在 GitHub 合併）。

備註：
- REQ-193 第 (a) 路徑（web-fetch subagent 問答、via=subagent）未在此批次；工具註解與 REQ-193 皆明定為後續 PR，OQ-1 需 PM 裁決 moda 能力，本批僅實作 (b) direct mode，不列為缺陷。
- docs/usage.md 兩處新增 userinfo 拒絕說明內容重複（約行 2040 與 6704），屬文件小瑕疵，不影響判定。
- checks.md 旗標 docs/usage.md:4884「private-key」為既有 mTLS 環境變數說明（CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION），非本 diff 新增，無需修正。
- 本 tab 權限僅 Read／Grep／Glob／Edit 本單，未執行建置與測試；build/test/lint 由合併腳本另行判定，建議合併前確認 oh-my-moda-agent `--test it sa193_` 與 `--lib` 綠燈。
