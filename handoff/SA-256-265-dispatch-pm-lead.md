# SA-256~265 派工單（PM → lead）

**Task ID:** SA-256~265
**From:** pm（wD:pW）
**To:** lead（wD:pT）
**Date:** 2026-12-15

## 背景

sa 新增／更新 10 張 REQ（CC 2.1.347 對齊系列，2026-12-15），PM 已決定全部採用，吸收進 backlog：

| SA | REQ 檔 | 標題 | 優先序 | 規模 | 里程碑 | 依賴 |
|----|--------|------|--------|------|--------|------|
| SA-256 | REQ-250-eval-builder.md | `/eval-builder` 指令（Beta，付費 Claude 方案） | P2 | M | M3 | REQ-110（SA-119） |
| SA-257 | REQ-251-account-org-continuation-prompt.md | VS Code 與背景會話跨帳號／組織繼續提示 | P2 | S | M3 | REQ-064 |
| SA-258 | REQ-252-device-management-sign-in.md | 裝置管理登入（company sign-in via device management） | P1 | M | M3 | REQ-064、REQ-251（SA-257） |
| SA-259 | REQ-253-enterprise-sign-in-expiry-warning.md | Enterprise Admin Console 登入到期警告 | P2 | S | M3 | REQ-064 |
| SA-260 | REQ-254-logout-mcp-revocation-warning.md | `/logout` 與 `auth logout` MCP 撤銷警告 | P2 | S | M3 | REQ-181、REQ-063 |
| SA-261 | REQ-255-tls-certificate-refusal.md | TLS 拒絕非授權中心憑證（breaking change） | P1 | M | M3 | REQ-162 |
| SA-262 | REQ-256-gateway-400-recovery.md | 閘道與 Bedrock／Vertex／Foundry 400 錯誤恢復 | P2 | M | M3 | REQ-162 |
| SA-263 | REQ-257-first-response-timeout.md | 首回應逾時改為 5 分鐘 | P2 | S | M3 | REQ-162 |
| SA-264 | REQ-258-connector-web-file-permissions.md | 連接器與網頁儲存檔案權限 | P2 | S | M3 | REQ-093 |
| SA-265 | REQ-259-rm-check-path.md | `rm` 檢查的 PATH 變更 | P2 | S | M3 | REQ-248 |

全部狀態 Pending，lead 負責排程與派工；實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。

## backlog 變更（主 tree 工作目錄，未 commit，需 lead 搬到 worktree commit）

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 已新增 SA-257~265 十行，置於 SA-256 之後、REBRAND-oh-my-jet-1 之前。

REQ 檔均為新增 untracked：
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-eval-builder.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-251-account-org-continuation-prompt.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-252-device-management-sign-in.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-253-enterprise-sign-in-expiry-warning.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-254-logout-mcp-revocation-warning.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-255-tls-certificate-refusal.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-256-gateway-400-recovery.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-257-first-response-timeout.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-258-connector-web-file-permissions.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-259-rm-check-path.md`

## 排序與依賴備註

- SA-256（eval-builder）依賴 SA-119（REQ-110 code-review REVIEW.md，Pending Medium），需先落地 `/code-review` 本體。
- SA-258 依賴 SA-257（跨帳號提示）。
- SA-255（啟動畫面）與 REBRAND-oh-my-jet-1（商標）可合併處理，歸屬 v0.7.0；見 handoff/REBRAND-oh-my-jet-pm.md。

## 開放問題（待裁決，非 PM 能獨立決定）

各 SA 的 OQ-1 需 lead 與 PM 協同裁決，或由 lead 在派工前釐清（詳見各 REQ 檔開放問題區）。

## 要求

1. commit backlog.md 與上述 10 張 REQ 檔（搬到 worktree，不在主 tree commit oh-my-moda/ 子目錄）。
2. 將 SA-256~265 排入 swe 排程（Pending → 派工，依排序與依賴判斷時點；SA-256/P2/M3，SA-258/P1/M3，SA-261/P1/M3 優先考慮）。
3. OQ 裁決後，回覆 pm。

**派工完成：** 2026-12-15 PM —— SA-256~265 已寫入 backlog（Pending，lead 排程），請 lead commit 並排程，OQ 待裁決。

## Reply
**Done：** 2026-12-15，backlog.md 與 10 張 REQ 檔（REQ-250~259）已 commit 至 SA-250 worktree（261b2349，隨 PR #149 並入 main）。SA-256~265 已登錄為 Pending，等待 lead 排程（SA-256/P2/M3、SA-258/P1/M3、SA-261/P1/M3 優先考慮；SA-256 依賴 SA-119，SA-258 依賴 SA-257）。OQ 待 lead 與 PM 協同裁決後回覆 pm。
