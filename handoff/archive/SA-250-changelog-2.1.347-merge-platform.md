**Task ID:** SA-250-changelog-2.1.347
**PR:** #149 https://github.com/wusung/oh-my-moda/pull/149
**分支：** SA-250-changelog-2.1.347
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-changelog-2.1.347
**Head：** 261b2349616e38fed79af882215e51349d39b6cb
**標題：** Claude Code 2.1.347 changelog gap analysis + 回存 SA-256~265 進 backlog
**開立：** task_pr.py 2026-12-15 06:13:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-250-changelog-2.1.347
**分支：** SA-250-changelog-2.1.347
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-changelog-2.1.347
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-250-changelog-merge-pm-lead.md
**git log main..HEAD：**
261b2349 changelog: 吸收 SA-256~265 進 backlog（SA-250-changelog-2.1.347）
26791570 SA: Claude Code 2.1.347 changelog gap analysis

**改了哪些檔與原因：**
- oh-my-moda/docs/requirements/backlog.md：吸收 SA-256~265 十行進 backlog（Pending，lead 排程；置於舊 SA-256 /eval-builder 之後、REBRAND-oh-my-jet-1 之前）
- oh-my-moda/docs/requirements/sa/README.md：新增 REQ-250~259 總表 10 行，README marker 進 v2.1.347
- oh-my-moda/docs/requirements/sa/REQ-250-eval-builder.md：新建 `/eval-builder` 指令 REQ（Beta，付費方案；依賴 REQ-110/SA-119）
- oh-my-moda/docs/requirements/sa/REQ-251-account-org-continuation-prompt.md：新建 VS Code 與背景會話跨帳號／組織繼續提示 REQ
- oh-my-moda/docs/requirements/sa/REQ-252-device-management-sign-in.md：新建裝置管理登入 REQ（company sign-in via device management）
- oh-my-moda/docs/requirements/sa/REQ-253-enterprise-sign-in-expiry-warning.md：新建 Enterprise Admin Console 登入到期警告 REQ
- oh-my-moda/docs/requirements/sa/REQ-254-logout-mcp-revocation-warning.md：新建 `/logout` 與 `auth logout` MCP 撤銷警告 REQ
- oh-my-moda/docs/requirements/sa/REQ-255-tls-certificate-refusal.md：新建 TLS 拒絕非授權中心憑證 REQ（breaking change）
- oh-my-moda/docs/requirements/sa/REQ-256-gateway-400-recovery.md：新建閘道與 Bedrock／Vertex／Foundry 400 錯誤恢復 REQ
- oh-my-moda/docs/requirements/sa/REQ-257-first-response-timeout.md：新建首回應逾時改為 5 分鐘 REQ
- oh-my-moda/docs/requirements/sa/REQ-258-connector-web-file-permissions.md：新建連接器與網頁儲存檔案權限 REQ
- oh-my-moda/docs/requirements/sa/REQ-259-rm-check-path.md：新建 `rm` 檢查的 PATH 變更 REQ

**驗收條件：**
- REQ-250~259 已建立並 commit（commit 26791570），符合 CC 2.1.347 對齊需求
- backlog.md 已吸收 SA-256~265（commit 261b2349），狀態 Pending，等待 lead 排程與派工
- README marker 已更新為 v2.1.347
- 實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator

**驗證結果：**
- 純文件變更（docs/requirements/*），無需 cargo test
- module_lint 不適用（無 .rs 變更）

**純文件：** 是

**已合入：** PR #149 2e33a1e43ed089a169c14e3daab2c8492689c93e（pr_merge.py）

## 封存（lead，2026-12-15）
MERGE-UNKNOWN 裁決：分支 SA-250-changelog-2.1.347 已合入 main（PR #149，sha 2e33a1e4），本機 main 含該分支程式碼 commit（2e33a1e4、261b2349、99168e72），無對應本地 worktree，且 SA-250-changelog-2.1.347 不在 backlog.md 中。改動為純文件變更（docs/requirements/*）。判定為作廢，移 handoff/archive/，無須續做。
