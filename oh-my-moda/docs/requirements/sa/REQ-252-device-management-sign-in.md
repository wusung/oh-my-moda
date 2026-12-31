# REQ-252：裝置管理登入（company sign-in via device management）

**狀態：** 已採用（PM 2026-12-31，732684d96）。OQ-2、OQ-3 裁決見「開放問題」。

## 功能描述
支援透過裝置管理的公司登入：在 managed settings 設定 `inferenceIdpOidc` 與 `ANTHROPIC_BASE_URL`，使用者即可透過身分提供者（IdP）登入，無需 `apiKeyHelper` 指令碼。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Added company sign-in through device management: set `inferenceIdpOidc` and `ANTHROPIC_BASE_URL` in managed settings, and people sign in through your identity provider with no `apiKeyHelper` script」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為企業使用者，我希望能透過公司身分提供者登入 ommd，無需 `apiKeyHelper` 指令碼，以符合公司身分管理政策。

# 功能需求（FR）
來源：https://code.claude.com/docs/en/settings-reference#inferenceidpoidc 、https://code.claude.com/docs/en/llm-gateway-rollout 「Set up sign-in with company accounts」、https://code.claude.com/docs/en/errors（2026-12-31 讀取）。以下未標「ommd 自訂」者依官方文件，未實測。

- **FR-252-01 設定格式：** `inferenceIdpOidc` 是物件：`clientId`（必填）；`issuer`（除非同時設 `authorizationUrl` 與 `tokenUrl`，否則必填）；`bearerTokenType`（`id_token` 預設，或 `access_token`）；`scopes`（`access_token` 時必填；預設 `openid profile email offline_access`）；`appendOfflineAccess`（預設 `true`；`id_token` 模式且自訂 `scopes` 時不附加 `offline_access`，照 CC 2.1.357 實測，PM 2026-12-31）；`resource`；`redirectHost`（`127.0.0.1` 預設，或 `localhost`）；`redirectPort`（預設任選空埠）。
- **FR-252-02 生效來源：** 只讀本機的 managed 來源（`managed-settings.json`、macOS plist、Windows HKLM）。使用者、專案、local、`--settings`、server-managed、policy helper 輸出中的值忽略；選用雲端供應商時忽略。整個物件取自同一個來源，不跨層合併欄位。
  - 欄位檢查（ommd 自訂）：`issuer`、`authorizationUrl`、`tokenUrl`、`resource` 須為 `https` 網址；`bearerTokenType` 只接受兩個值；`redirectHost` 只接受 `127.0.0.1`、`localhost`；`redirectPort` 為 1～65535 的整數。違反者依 FR-252-06；未知欄位忽略並警告一次。
  - 格式錯誤時啟動照常、警告一次（含欄位名稱）；公司登入與模型請求依 FR-252-06 失敗，不退回其他登入方式或其他金鑰。
- **FR-252-03 端點：** 寫在 managed 的 `env.ANTHROPIC_BASE_URL`，須為 `https`。官方沒有名為 `ANTHROPIC_BASE_URL` 的頂層設定鍵；寫成頂層鍵時不採用，啟動警告一次並指出應寫在 `env`（警告為 ommd 自訂）。
- **FR-252-04 登入流程：** `/login` 與 `auth login` 在有生效的 `inferenceIdpOidc` 時走授權碼流程。不需要 client secret，不依賴 `apiKeyHelper`。明確指定公司登入用隱藏旗標 `auth login --organization-gateway`（照 CC，PM 2026-12-31）：非終端機時拒絕；沒有生效的 managed `inferenceIdpOidc` 時結束碼非 0。
  - 端點：有 `authorizationUrl`、`tokenUrl` 時用它們；否則讀 `<issuer>/.well-known/openid-configuration`，其中的 `issuer` 須與設定完全相同。
  - 授權請求帶 `response_type=code`、`client_id`、`redirect_uri`、`scope`、`state`、`nonce`、`code_challenge`（`S256`），有設定時帶 `resource`。`state`、`nonce`、verifier 每次登入重新以安全亂數產生（PKCE、`state`、`nonce` 為 ommd 自訂，依 RFC 8252 與 OIDC Core；CC 是否使用未查到）。
  - 導回：只在 loopback 監聽 `<redirectHost>:<redirectPort 或任選空埠>`，路徑 `/gateway-sign-in/callback`。指定埠被占用 → 結束並指出埠號，不改用別的埠。
  - 路徑不符的請求回 404、繼續等。`state` 缺少或不符 → 拒絕該請求、不換 token、繼續等。帶 `error` → 登入失敗，顯示錯誤碼。成功導回只接受一次，收到後關閉監聽。
  - 開不了瀏覽器時印出完整網址。逾時 5 分鐘（ommd 自訂）；`Esc`／`Ctrl+C` 取消。兩者都關閉監聽、不寫入憑證；互動模式中會話不結束。
  - `id_token`：檢查 `aud` 含 `clientId`、`exp` 未過、`nonce` 相符；有 discovery 時另檢查 `iss` 與 JWKS 簽章。任一不符 → 登入失敗、不寫入。
- **FR-252-05 送出的憑證：** 公司登入的會話只送這個 token（`Authorization: Bearer`，型別依 `bearerTokenType`），不送使用者的 API key、auth token、`apiKeyHelper` 輸出或其他登入；不送 `x-api-key`；`ANTHROPIC_CUSTOM_HEADERS` 中的 `Authorization`、`x-api-key` 丟棄。可否送往某端點依 REQ-184 FR-184-09 的 IdP 例外。
- **FR-252-06 不得假登入：** 下列情形一律結束碼非 0、不寫入也不更動任何憑證、stdout 不得出現登入成功字樣：
  - 指定公司登入但沒有生效的 `inferenceIdpOidc`（未設定，或只在非 managed 層）。訊息說明須由 managed settings 提供。
  - `inferenceIdpOidc` 格式錯誤（不是物件、缺 `clientId`、缺 `issuer` 且兩個網址沒有同時給、`access_token` 缺 `scopes`、FR-252-02 的欄位檢查不過）。訊息指出欄位。
  - IdP 拒絕、逾時、回應無法解析，或 token 檢查不過。
  沒有 `inferenceIdpOidc` 時，一般 `auth login` 照常。
- **FR-252-09 現行裝置碼流程：** 移除模擬流程與自訂的 `/device/code`、`/device/token` 流程。`--method device`、`--device-code-flow` 結束碼非 0、不寫憑證，訊息指向 `auth login`（REQ-101 的條文由本條取代；`--device-code-flow` 不列在 `--help`，見 OQ-2）。
- **FR-252-07 保存、更新與到期：** 憑證庫（0600）保存送出用的 token、refresh token、到期時間、帳號顯示名稱，以及發行它的 `issuer`／`tokenUrl` 與 `clientId`；不寫 log。到期時間取所送 token 的 `exp`，沒有時用 `expires_in`。到期前或收到 401 時以 refresh token 更新一次，同時的多個請求共用一次更新；回應帶新的 refresh token 時取代舊的。沒有 refresh token 或更新失敗時：
  - 互動模式顯示需要以 `/login` 重新登入，會話不結束。
  - `-p`、背景與其他子命令結束碼 1，訊息指示先互動登入。
  - 不改用其他金鑰，不送出過期 token。
  生效的 `issuer`／`tokenUrl` 或 `clientId` 與保存值不同時，視為未登入。官方的 `Cloud gateway session expired — run /login to reconnect.` 是 Claude apps gateway 的訊息；公司登入到期的確切訊息未寫。
- **FR-252-08 登出與狀態：** `/logout`、`auth logout` 刪除本機保存的公司登入全部欄位（不呼叫 IdP 撤銷，ommd 自訂）；之後的模型請求依 FR-252-07 要求重新登入。`/status` 有生效設定時顯示 `Gateway sign-in` 列：帳號名稱，或 `not signed in`（官方文件）。`auth status` 的 JSON 表示是否已登入、方法、帳號、到期時間（欄位名為 ommd 自訂），不含 token；已過期且無法更新時 `loggedIn` 為 `false`。
- **FR-252-10 舊的 `Device` 憑證：** 現行流程存入的 `Device` 憑證沒有發行者與到期資料，一律不送出、視為未登入，提示重新登入一次；不自動刪除，`auth logout` 與下次成功登入時移除或取代。

# 非功能需求（NFR）
- NFR-252-01：登入流程與既有認證（API Key、OAuth）並存；沒有 `inferenceIdpOidc` 時行為不變。
- NFR-252-02：`cargo test --workspace` 全綠。

# 驗收條件（可測試）
使用測試用 managed 路徑、假 IdP（記錄請求）與本機 `https` 閘道 stub；`G` 為閘道。每條的對照只差一個條件。
- AC-252-01：managed 物件與 `env.ANTHROPIC_BASE_URL=G` → 登入時瀏覽器網址含 `clientId`、導回位址符合 FR-252-04；完成後 `G` 收到 `Authorization: Bearer <id_token>`。改 `bearerTokenType: "access_token"` 加 `scopes` → 收到 access token。
- AC-252-02：同時設 `ANTHROPIC_API_KEY`、`apiKeyHelper` → `G` 只收到 IdP token，helper 沒有執行紀錄。
- AC-252-03：`inferenceIdpOidc` 只放使用者設定 → 指定公司登入時結束碼非 0，憑證檔逐位元不變，假 IdP 0 個請求。對照：移到 managed → 開始登入。
- AC-252-04：缺 `clientId`（其餘正確）→ 同上，訊息含 `clientId`。
- AC-252-05：`--method device`、`--device-code-flow`（有、無 `inferenceIdpOidc` 各一次）→ 結束碼非 0、沒有 `Authentication successful`、憑證檔不變。
- AC-252-06：token 端點回 `expires_in: 1` 與 refresh token → 2 秒後的請求先打更新端點，`G` 收到新 token。對照：不回 refresh token → `-p` 結束碼 1、`G` 0 個請求。
- AC-252-07：更新端點回 400 → 舊 token 不送出，提示重新登入。
- AC-252-08：全程的 stdout、stderr、debug log 不含任何 token。
- AC-252-09：導回請求的 `state` 改一個字元 → token 端點 0 個請求，仍在等待；隨後正確的 `state` → 成功。
- AC-252-10：`id_token` 的 `nonce`、`aud`、`exp` 各錯一項 → 結束碼非 0、憑證檔不變。對照：全部正確 → 成功。
- AC-252-11：`redirectPort` 指定的埠已被占用 → 結束碼非 0、訊息含埠號。取消與逾時（測試用縮短值）→ 埠已釋放、憑證檔不變。
- AC-252-12：登入後 `auth status` 顯示帳號與到期、不含 token；`auth logout` 後 `loggedIn: false`，下一次 `-p` 對 `G` 0 個請求。
- AC-252-13：憑證庫只有舊格式 `Device` 憑證 → `-p` 結束碼 1、`G` 與預設端點 0 個請求，提示重新登入。
- AC-252-14：登入後把 managed 的 `clientId` 改掉 → 視為未登入、舊 token 不送出。

# 前置
`oh-my-moda-agent/src/auth/chatgpt/`（SA-366，PR #1097，尚未合入）已有 loopback 回呼接收、PKCE 與 ID token 驗證，可共用。

# 現況（ommd main，2026-12-31 讀程式）
- `inferenceIdpOidc` 是字串（`oh-my-moda-config/src/settings.rs:186`），型別不符時靜默視為未設定（`from_file.rs:181`）。
- 走自訂的裝置碼端點 `{值}/device/code`、`/device/token`（`oh-my-moda-agent/src/device_code_flow.rs:105-108`），不是瀏覽器導回。
- 沒有生效值時跑模擬流程並印 `Authentication successful!`（同檔 :101-103、:239-245）。
- `expires_at` 固定為空（:230）。

# 開放問題
| 編號 | 問題 | 建議 |
|---|---|---|
| OQ-2 | `--device-code-flow`（REQ-101）移除後是否保留旗標 | 保留解析、回錯誤指向 `auth login`（FR-252-09）。需 PM 裁決並同步 REQ-101 |
| OQ-3 | 派工 | 依 lead 裁決整份一起派；REQ-184 AC-184-27～33 同批。前置 PR #1097 |

**PM 裁決（2026-12-31）：** OQ-2 照建議，旗標保留解析但不列在 `--help`，回錯誤指向 `auth login`。依據：Claude Code 2.1.358 的 `--help` 與 `auth login --help` 沒有裝置碼旗標；保留解析只為給出遷移訊息。OQ-3 整份一起派。

## 相依
- REQ-064 認證方式（SSO / 組織登入）
- REQ-251 跨帳號／組織繼續提示

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P1
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-064[REQ-064 認證方式] --> REQ-252[REQ-252 裝置管理登入]
    REQ-252 --> REQ-251[REQ-251 跨帳號／組織繼續提示]
```

## 變更紀錄
- 2026-12-31：依 lead 裁決補到可派工：欄位檢查、授權碼流程、保存更新登出、舊憑證、前置；FR-252-09、10，AC-252-09～14。
- 2026-12-31：SA-258：依官方格式重寫 FR-252-01～08 與 AC-252-01～08（物件格式、managed 來源、`env.ANTHROPIC_BASE_URL`、不得假登入、到期）。
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義裝置管理登入需求。