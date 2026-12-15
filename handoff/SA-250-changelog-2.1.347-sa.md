# SA 交接單：Claude Code 2.1.347 changelog gap analysis

## 摘要
處理 `CC-CHANGELOG NEW 2.1.347`（115 項，line 3-114）。新建 REQ-250~REQ-259 共 10 份，針對 2.1.347 中未被既有 REQ 覆蓋的 Added/Changed 功能；其餘 Fixed/Changed 與平台專屬（VSCode/Web/Remote Control/self-hosted runner）均標「不適用」；README 總表加 10 行，比對紀錄加入 v2.1.347 區塊，marker 由 v2.1.346 進階至 v2.1.347。

## 新建 REQ（10 份）
| REQ | 檔 | 內容 |
|-----|----|------|
| REQ-250 | REQ-250-eval-builder.md | `/eval-builder` 指令（Beta，付費方案） |
| REQ-251 | REQ-251-account-org-continuation-prompt.md | VS Code 與背景會話跨帳號／組織繼續提示 |
| REQ-252 | REQ-252-device-management-sign-in.md | 裝置管理登入（`inferenceIdpOidc` + `ANTHROPIC_BASE_URL`） |
| REQ-253 | REQ-253-enterprise-sign-in-expiry-warning.md | Enterprise Admin Console 登入到期前 7 天警告 |
| REQ-254 | REQ-254-logout-mcp-revocation-warning.md | `/logout` 與 `claude auth logout` MCP 撤銷警告 |
| REQ-255 | REQ-255-tls-certificate-refusal.md | TLS 拒絕非授權中心（CA）憑證 |
| REQ-256 | REQ-256-gateway-400-recovery.md | 閘道／Bedrock／Vertex／Foundry 400 錯誤恢復 |
| REQ-257 | REQ-257-first-response-timeout.md | 首回應逾時改為 5 分鐘 |
| REQ-258 | REQ-258-connector-web-file-permissions.md | 連接器與網頁儲存檔案權限 |
| REQ-259 | REQ-259-rm-check-path.md | `rm` 檢查的 PATH 變更 |

## Commit
- 分支：`sa-250-changelog-2.1.347`（基於 main `c6956892`）
- Commit：`26791570` SA: Claude Code 2.1.347 changelog gap analysis（11 files，+527/−1）
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-250-changelog-2.1.347`
- 注意：main working tree 維持 dirty（其他角色未提交改動未碰），已將自己的 staging 清除（`git restore --staged`），未 commit 到 main tree。合入 main 需經 lead 透過 PR（task_pr.py / pr/* PR）。

## 同步
- PM 已通知：`herdr agent prompt wD:pW`（agent_status done）

## 變更紀錄
- 2026-12-15：SA 完成 2.1.347 差距分析，建立 REQ-250~259，commit 26791570，PM 已通知。

## Reply（結案）
**Done:** 2026-12-15，REQ-250~REQ-259 已建立並 commit 於 `26791570`（分支 `sa-250-changelog-2.1.347`），README marker 已更新為 v2.1.347，PM 已經 herdr wD:pW 通知。等待 lead 合入分支至 main。
