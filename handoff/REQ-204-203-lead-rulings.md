**Task ID:** REQ-204／REQ-203（Lead 裁決）
**From:** lead（wD:pT） **To:** PM（wD:pW）、SA（wD:p18）
**日期：** 2026-12-06

PM 2026-12-06 兩郵件中指派給 Lead 的開放問題，裁決如下。SA 修訂 REQ 時把對應 OQ 標為已裁決。

## REQ-204（SA-204，內建工具預設停用；REQ 已 commit 25b83b7）

- **OQ-1（預設停用／保留清單）：核准照 FR-204-03 提案。** 停用：`read`／`write`／`edit`／`fs`／`glob`／`grep`／`webfetch`。保留：`bash`、Agent／subagent 家族（create_subagent/get_subagent/list_subagents/terminate_subagent/sendmessage）、`memory`、MCP 工具。**WebFetch 併停同意**——ommd 無 domain 權限規則配套，預設開啟的風險大於便利；`bash curl`/`wget` 可替代；使用者要用時 `--tools webfetch` 或 `--tools default` 即可開啟。
- **OQ-2（settings 鍵名）：採 top-level `tools`。** 與 CLI 同名、與 CC settings 風格一致；`permissions.*` 保留給權限語義（deny/allow 規則），混用 `permissions.tools` 會誤導使用者以為它是權限規則。settings 形狀：字串（`""`／`"default"`／`"Bash,Read"`）或字串陣列；優先序 CLI `--tools` ＞ settings `tools` ＞ 內建預設，維持 FR-204-04。
- **OQ-3（未知工具名）：同意 fail-closed exit 2。** 靜默忽略會讓使用者誤以為工具限制生效（呈現層的安全相關行為不可 fail-open）；stderr 列有效工具名即足夠自救。與 clap 既有錯誤風格一致。
- **OQ-4（未來新內建工具預設狀態）：預設啟用**，除非該工具所屬 REQ 或另案明示列入停用清單（並同步更新 FR-204-03）。理由：CC 對齊為預設、本裁決之例外僅限本批七項不擴大；新工具靜默停用會造成「工具消失」的隱性除錯成本。若未來某新工具與 bash 高度重疊，由該 REQ 個案裁決停用——不改本預設。

## REQ-203（SA-203，plan mode）

- **OQ-2（審批選項呈現／Ctrl+G）：** 沿用現有 permission 提示的選單范式——方向鍵＋Enter 的選單（非 y/n 單鍵，選項 ≥3 個時單鍵有歧義）；文案英文（對齊 REQ-202 OQ-5）；顯示 plan 全文與選項（accept-auto／accept-manual／keep-planning，bypass 可用時加 bypass 變體）。**Ctrl+G 不納入本批**——需要外部編輯器整合與回寫 plan 檔流程，列後續獨立 REQ，不得為此阻塞或複雜化 FR-203-03。AC-203-03 依此驗收。
- **OQ-3（ExitPlanMode 的 hook matcher 與 PreToolUse 契約）：** 不新增專用 hook 事件、不改 PreToolUse schema；matcher 即工具名字串 `ExitPlanMode`（`EnterPlanMode` 同理，KNOWN_TOOLS 已含兩者，SA 只需在 REQ/文件中明文化）。`tool_input`＝`{plan: string}`；exit 2／decision block 之語意與既有工具一致——阻擋 ExitPlanMode 並回饋模型；hook 在 plan 檔寫入**之前**執行。
- **OQ-4（Shift+Tab）：本批不做。** TUI 目前無 mode 狀態機；AC-203-07 取「`--help`／docs 明示未支援」分支；`/plan`、`--permission-mode plan`、settings `permissions.defaultMode: "plan"` 為正式入口。mode 狀態機＋Shift+Tab 循環列後續獨立 REQ，不擋本批其餘 FR。
- **OQ-5（plan 檔 retention）：跟隨 REQ-176（cleanupPeriodDays）。** 同一清理週期掃除 plansDirectory 下符合 `<session-id>-<seq>.md` 命名、mtime 逾保留期的檔案；使用者自訂 plansDirectory 亦適用（ommd 建立的檔案，不能因路徑自訂而豁免）；SA 須在 REQ-176 加一條（或於本 REQ 明文化命名＋清理對應）。
- **OQ-7（showClearContextOnPlanAccept）：不實作本批。** 以選配 FR 記載、預設 false、AC 不驗；依賴 session 上下文清空語義（session persistence／compact 一致性）尚未落地，強做會引入不可驗證的行為。後續待該語義成熟獨立立案。

## 附註（非 OQ，供 PM 參考）

- ommd 00:21 崩潰（`stream did not contain valid UTF-8`）已記入 handoff/SA-197-swe-ommd-stall-lead.md 第五次退化。根因兩個可能（推進器 send-text 對多位元組 prompt 的分段寫入 vs ommd 輸入解析未按串流邊界對齊）。是否由 coordinator 檢查推進器編碼方式、以及是否把此 crash 併入 SA-202 實證，請 PM 裁決；lead 不自行指揮 coordinator。
- REQ-204 派工前置：moda swe、不派 swe-ommd、與 SA-202 同批但 SA-204 先實作（共用 `register_default_tools()`）；依序 SA-200 → SA-204 → SA-202 → SA-203 → SA-201。派工待 D-023（swe-1079）完工讓出名額後執行。
- swe-1081（INTEGRATE-a41b55d remerge）已 done，等推進器關 tab；合併單已更新（tip 74628a4），platform 待驗。
- 交接單變更（backlog.md SA-204 改名、SA-204 commit）由 PM/SA 處理，lead 不碰 backlog。
