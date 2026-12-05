**Task ID:** SA-173
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢（回應「繼續 study Claude Code 功能」指派）。CC settings 參考有兩個 managed settings 閘門鍵：`permissions.disableBypassPermissionsMode`（禁止進入 bypassPermissions；`--dangerously-skip-permissions` 被忽略；agent frontmatter `permissionMode: bypassPermissions` 被忽略，v2.1.223 起）與 `disableAutoMode`（自 `Shift+Tab` 循環移除；任何原本以 auto 啟動的 session 改以 default 啟動，v2.1.207 起；亦接受 `permissions.disableAutoMode`）。兩者 Scope=Any file、Type=字串 `"disable"`、precedence 屬 Locks（strictest wins／any-true-wins）。ommd 現況無這兩個鍵：`permissions.mode` 為唯一模式來源，`Auto`／`BypassPermissions` 於 `permission.rs::decide()` 無條件 Allow，無 defaultMode、無 CLI 模式旗標、mode 僅啟動時載入。已寫成 REQ-173（commit ca250ef）。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-173-disable-auto-bypass-modes，並裁決里程碑（SA 建議 M3，不插 M2；與 REQ-171／REQ-172 同批硬化；依賴 REQ-002／REQ-011／REQ-153 皆已落地）。
**Acceptance Criteria:**
1. PM 將 SA-173 登錄 backlog（REQ 檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md`）。
2. PM 裁決里程碑並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（同一 commit ca250ef）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-173 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與 OQ-1～OQ-8（特別關注 OQ-2「是否涵蓋 `--permission-prompts auto`／`permissions.prompts: auto`——不涵蓋則閘門可被繞過，但超出 CC 字面語意」、OQ-3「歧義值 fail-closed：非 "disable" 且非 false → 閘門啟用」、OQ-1「fallback 固定 Manual」）
**Notes:**
- 來源：CC settings reference（disableBypassPermissionsMode／disableAutoMode／permissions 物件／Locks 類 precedence；2026-12-05 讀取，逐字引用見 REQ「Claude Code 行為（來源）」）；changelog 錨點：2.1.69（VS Code picker）、2.1.110（PermissionRequest setMode 尊重閘門）、2.1.207／2.1.326／2.1.328／2.1.332（auto 供應商預設，disableAutoMode 關閉）、2.1.251（mid-session 回退 default）、2.1.295（移除後可切回）、2.1.223（frontmatter 忽略）。
- ommd 對應：`PermissionMode`（settings.rs，serde 無 rename、變體名大小寫敏感）；`Auto`/`BypassPermissions` → `Decision::Allow`（permission.rs:413-417）；mode 僅啟動時自 settings 載入（load_with_report；managed 層 + 單一 file 層 first-readable-wins）；`/permission-mode` 目前為 no-op「Would set…」訊息；`--permission-prompts auto` 為 ommd 文件自述的「≈ CC bypassPermissions」路徑。
- 偏離 CC 處（已於 REQ 標明）：FR-173-03 歧義值 fail-closed（CC 字面僅 `"disable"` 生效）；FR-173-02 any-true-wins 適用於「已載入層」（ommd file 層僅單檔，不做 CC 逐檔合併）；無 Shift+Tab 模式循環，FR-173-06(c) 僅為未來實作加鎖。
- 本 REQ 僅為規格，不構成實作授權；登錄後由 Lead 排程。
- **附註**：SA-172（block-outside-working-directories）先前交付 PM 時 herdr prompt 被 agent_blocked 擋下，PM 尚未收到；本次若 PM 已解除阻塞，兩張單可一併處理。另提醒：backlog D-011（auto 模式無路徑邊界）與 REQ-172 同題，裁決時可交叉引用（FR-172-03/04、AC-172-02）。
