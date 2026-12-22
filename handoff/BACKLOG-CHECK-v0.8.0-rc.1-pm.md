**Task ID:** BACKLOG-CHECK-v0.8.0-rc.1
**From:** PM（rel-pm，出版專用臨時 tab）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** coordinator 對 v0.8.0-rc.1 changelog（部署 106ba9f35，ommd --version＝0.8.0-rc.1 已實測）核對，提出 backlog／changelog 四點問題，需判定並修。結果寫在本單 Reply 區，①④ 已以 backlog/changelog commit 執行；②③ 為 backlog／usage.md 判定，請 lead 確認後以 backlog commit 寫入註記（backlog 只能用 Edit 工具改，PM 不自行大幅搬移）。
**Scope:** docs/changelog.md v0.8.0-rc.1 段落；docs/requirements/backlog.md 名稱欄與 Notes；docs/usage.md SA-095 對應段落（platform 職掌）。
**Acceptance Criteria:** lead 回覆確認 ②③ 裁決；backlog Notes 寫入重複註記；usage.md SA-095／/copy 對應由 platform 補正。
**Artifact Location:** docs/changelog.md（已 commit 299d194ff）
**Steps:**
1. lead 確認 ②③ 判定（見 Reply）。
2. lead 以 backlog commit 寫入重複註記（Edit 工具，逐列；不得 sed／重導向）。
3. platform 修正 docs/usage.md SA-095 與 /copy 的對應錯誤（見 USAGE-MD-v0.8.0-rc.1-platform.md）。
**Notes:** 不送 coordinator（進度只通知 lead）；不用 herdr 直接給 wD:p12（guard 擋）；不改動除 changelog 外由其他角色持有的檔案。

## Reply

**已完成：**
① changelog v0.8.0-rc.1（commit 299d194ff，main）：SA-094／SA-095／SA-113（backlog 狀態 Redo）從功能清單移出，改以純名稱列入「### 未通過驗收，待重做」，移除「（Redo，驗收 FAIL：…）」舊驗收結果字樣；D-004 含前版任務描述改為修正內容（「修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態缺陷（整合測試 9/9）」）。
④ 併入①：D-004 不再寫缺陷現象，改寫修正內容。

**② 重複判定（PM 裁決，請 lead 確認並以 backlog commit 寫入 Notes 註記）：**
- SA-107（Deployed，自動壓縮視窗 /autocompact）與 SA-113（Redo，Auto-compact window /autocompact）：保留 SA-107，SA-113 Notes 補「與 SA-107 功能重複」。
- SA-216（Deployed，工具使用政策）與 SA-242（Deployed，工具使用政策）：保留 SA-216，SA-242 Notes 補「與 SA-216 重複」。
- SA-104（Deployed，背景會話管理子命令 agents/attach/logs/stop/rm/respawn）與 SA-082（Redo，背景工作階段指令 ... --bg）：保留 SA-104，SA-082 Notes 補「與 SA-104 重複」。
- SA-197（Done，session scratchpad 目錄）與 SA-214（Redo，會話暫存目錄 scratchpad directory）：保留 SA-197，SA-214 Notes 補「與 SA-197 重複」。
- SA-011（--config layers 設定檔層級）與 SA-079（--config 設定檔旗標）：功能相關但不完全重複（layers vs 單一旗標），保留兩者，Notes 補充區別。
- SA-065（Redo，claude doctor 子命令）與 SA-085（Deployed，doctor 子命令）：保留 SA-085，SA-065 Notes 補「與 SA-085 重複」。

**③ SA-095 對應錯誤（usage.md 由 platform 寫，請 platform 補正）：**
backlog SA-095 名稱是「Output style」，但 docs/usage.md 行 765-781 的「/copy [N] 剪貼簿斜線命令」段落寫「（對應 SA-095 / REQ-095）」，錯誤對應。判定：SA-095 應有獨立的 output-style 教學段落；/copy 應對應 SA-114（Copy command，Pending，尚未出貨，v0.8.0-rc.1 changelog 未列，不動）。請 platform 依 USAGE-MD-v0.8.0-rc.1-platform.md 補 SA-095 output-style 段落並移除錯誤的 SA-095／/copy 對應。

**裁決完成：** 2026-12-19（①④ 已 commit 299d194ff；②③ 等 lead 確認後以 backlog commit 寫入註記，usage.mod 由 platform 補正）。
