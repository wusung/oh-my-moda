# REQ-346：受管政策輔助程式（managed `policyHelper`）

**狀態：** Blocked（PM 裁決 2026-12-26，backlog SA-409，commit 155caa54a）。OQ-1 本輪不採用、延後；解除條件見 OQ-1。
**來源：** Claude Code 官方 settings-reference（2026-12-26 擷取，`ommd-sandbox/sa-tmp/sa-patrol-20261225/settings-reference.md`，`policyHelper` 與 `Helper failures` 節）；changelog 比對已到 v2.1.358（`cc-changelog.sh` UPTODATE）。
**相關：** REQ-164／REQ-165（managed 設定）、REQ-167（managed hooks）、REQ-011（設定層級與驗證）、REQ-340（managed 其他鍵）、REQ-345（managed `allowedProviders`）。

# 功能描述
managed 鍵 `policyHelper` 指定一個由管理員部署的可執行檔。Claude Code 於啟動、接受第一則提示前執行它；其 stdout 的 JSON 信封中 `managedSettings` 即為本次會話的 managed 設定來源。用途：由裝置狀態、身分或遠端服務推導政策，而非靜態檔案。

官方未預設執行：未設定時，不執行任何程式。

# 官方規則（摘要）
- **作用範圍：** managed。只從 macOS plist、Windows HKLM 或 managed settings 檔讀取此鍵；server-managed settings、HKCU 與 host 傳入的父設定中的同名鍵忽略。
- **優先順序：** server-managed settings 在啟動時已下發政策 → 以 server-managed 為準，不執行 helper。
- **型別：** object，欄位 `path`（執行檔路徑）、`timeoutMs`（逾時）、`refreshIntervalMs`（背景重跑間隔）。
- **執行方式：** 無參數執行，環境變數含 `CLAUDE_CODE_VERSION`；從 stdout 讀取 JSON 信封，上限 1 MiB。
- **信封格式：** 設定放在 `managedSettings` 鍵下。缺少此鍵的裸物件不會報錯，也不套用任何設定（靜默忽略）。
- **生效：** `managedSettings` 成為本次執行的 managed 來源；不合併父設定；忽略 MDM、檔案與 HKCU 來源，但 cross-source 鍵（例：`forceRemoteSettingsRefresh`）仍從各來源讀取。
- **失敗判定：** `path` 違反 `policyHelper.path` 規則；`path` 非一般檔案；非零結束、逾時、無法啟動（例：不可執行）；stdout 或 stderr 超過 1 MiB；stdout 不是單一 JSON 物件，或 `managedSettings` 有無法修復的 schema 錯誤。
- **啟動失敗：** 印出原因並拒絕啟動（互動、`-p`、Agent SDK、背景會話與多數子命令皆拒絕）。非零結束時原因含 stderr（stderr 為空則含 stdout）；逾時時原因列 `timeoutMs`，不含輸出。
- **背景重跑失敗：** 保留上一次成功的政策；`/status` 顯示失敗原因直到下一次成功。

# ommd 現況
- 原始碼與 REQ 完整鍵名比對：無命中（`crates/` 無 `policyHelper`）。
- ommd 目前只讀 managed settings 檔；無 plist、HKLM 來源（Windows 不在一期範圍，見 deep links PM 裁決 2026-12-05）。
- ommd 未執行任何外部程式以取得政策。

# 功能需求（待 PM 採用後生效）
- **FR-346-01（讀取）：** 只從 managed settings 檔讀取 `policyHelper`。其他來源的同名鍵忽略，不報錯。
- **FR-346-02（未設定）：** 未設定時，不執行任何程式。
- **FR-346-03（執行）：** 設定存在時，於啟動、接受第一則提示前，以無參數方式執行 `path`，設定 `CLAUDE_CODE_VERSION`，依 `timeoutMs` 限時，讀取 stdout 的 JSON 信封（上限 1 MiB）。
- **FR-346-04（信封）：** 只接受含 `managedSettings` 鍵的物件。裸物件靜默忽略（不套用，不報錯）。
- **FR-346-05（生效）：** `managedSettings` 作為本次執行的 managed 來源；不與其他 managed 來源合併（cross-source 鍵除外，依 REQ-011 與 REQ-164 既有規則）。
- **FR-346-06（失敗）：** 依官方失敗條件判定；啟動失敗時印出原因並拒絕啟動（原因與逾時規則如上）。
- **FR-346-07（重跑）：** `refreshIntervalMs` 設定時，於背景重跑；失敗時保留上一次成功政策，並於 `/status` 顯示失敗原因。
- **FR-346-08（server-managed 優先）：** server-managed 在啟動時已下發政策時，不執行 helper。

# 非功能需求
- NFR-346-01：helper 的執行必須限時（`timeoutMs`）且有輸出上限（1 MiB）；超限即視為失敗。
- NFR-346-02：helper 的 stdout、stderr 不得寫入 log 之外的任何外部服務；輸出含憑證時不得印出（依 AGENTS 憑證規範）。
- NFR-346-03：測試使用假 helper 腳本（隔離 HOME，無外部網路），不得執行真實管理政策程式。

# 驗收條件
- AC-346-01：未設定 `policyHelper` 時，啟動不執行任何程式。
- AC-346-02：假 helper 輸出含 `managedSettings` 的信封 → 設定生效；輸出裸物件 → 不生效、不報錯。
- AC-346-03：helper 逾時 → 啟動拒絕，原因含 `timeoutMs`，不含 helper 輸出。
- AC-346-04：helper 非零結束 → 啟動拒絕，原因含 stderr（stderr 為空時含 stdout）。
- AC-346-05：背景重跑失敗 → 保留上一次成功政策，`/status` 顯示原因。

# 未決問題（OQ）
- **OQ-1（PM 裁決，2026-12-26）：** 本輪不採用，延後。執行外部程式取得政策會把信任邊界擴大到管理員部署的可執行檔，須先完成獨立安全審查。
  - **解除條件（三項須全部成立）：** (a) OQ-2 的 `path` 規則已摘錄並寫入本 REQ；(b) OQ-3 已裁決；(c) 獨立安全審查通過。
  - 在解除前，本 REQ 的 FR、AC 不排程、不實作。
- **OQ-2（待補，解除條件 a）：** `path` 的路徑規則（官方規定於 `policyHelper.path` 節）。本 REQ 尚未逐條摘錄，須由 SA 補齊。
- **OQ-3（待 PM 裁決，解除條件 b）：** ommd 的 managed 來源只有 managed settings 檔（無 plist、HKLM）。是否僅實作檔案來源，由 PM 裁決。

# 變更紀錄
- 2026-12-26：新增（官方 settings-reference 缺口，依 cc-changelog UPTODATE v2.1.358 巡檢）。
