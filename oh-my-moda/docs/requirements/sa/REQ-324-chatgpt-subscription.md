# REQ-324：以 ChatGPT 訂閱使用 OpenAI 模型

**狀態：** PM 已採用（2026-12-24），OQ-1～OQ-3 全部裁決。**任務：** SA-366（REQ-221 M4）。**前置：** REQ-323 第 2 批（Responses 協定）。
**來源：** 使用者 2026-12-24 指示（以 Claude Code 的介面使用 Codex 等模型）；PM 2026-12-24 採用可行性結論。
**官方文件（2026-12-24 讀取，沒有實測）：** https://developers.openai.com/siwc/token-sharing-open-source 及其下的 `/sign-in`、`/profiles-and-sessions`、`/models-and-inference`、`/token-reference`、`/errors-and-recovery`、`/preview-limitations`、`/self-hosted-vms`；介面規範 https://developers.openai.com/siwc/ui-ux-guidelines 。下文以「官方」表示。

# 功能描述
使用者以 ChatGPT 帳號登入 ommd 後，可用訂閱額度執行 OpenAI 模型，不需要 API key。

**與 Claude Code 的關係：** CC 沒有對應行為，全部屬 ommd 自訂，理由同 REQ-323。命令外形依 REQ-221。

**適用資格：** 官方限開源且在使用者本機執行的應用程式。ommd 為公開的 MIT 專案，符合資格。日後若收費或遠端代管，須先向 OpenAI 申請，並重新檢視本 REQ。這項能力目前是 preview，官方可能更改。

# 使用者故事
我有 ChatGPT Plus 或 Pro，想在 ommd 內使用同一份額度，不想另外購買 API 額度。

# 功能需求

## 一、供應商
- **FR-324-01 id：** 內建供應商 `chatgpt`，模型寫成 `chatgpt/<slug>`。它與使用者自訂的 `openai`（API key）是兩個供應商，憑證與計費不互通，也不自動互換。自訂供應商的判斷（`has_custom_provider`）與自訂供應商 id 清單不含 `chatgpt`：只寫 `providers.chatgpt` 不改變 `moda` 模型名稱的解讀。
- **FR-324-02 端點固定：** 只連下列主機，任何設定或環境變數都不能更改。測試以程式內注入的方式替換，正式執行檔不提供開關。
  - 登入與更新：`https://auth.openai.com`。
  - 模型：`https://api.openai.com/v1/models`、`https://api.openai.com/v1/responses`。不得使用 ChatGPT 的 `backend-api`。
- **FR-324-03 可用的設定：** `providers.chatgpt` 只接受 `models.<slug>` 的 `limit.context`、`capabilities`，層級限制同 FR-323-03。其他鍵忽略並警告。不接受 API key。context 上限只用 `providers.chatgpt.models.<slug>.limit.context`；沒有設定就視為未知，不向 `/v1/models` 查。專案設定不得選用 `chatgpt`：repo 內設定的 `model`、`fallbackModel`、子代理 `model` 若會從其他供應商改到 `chatgpt/…`，忽略並警告（FR-323-09），沒有任何自訂供應商時也一樣。
- **FR-324-04 client ID：** 首次登入以 `dynamic_agent_client` 註冊，使用 OpenAI 發給的 client ID。不得使用 Codex 或其他產品的 client ID，也不讀取其他產品的憑證檔（例如 `~/.codex/auth.json`）。

## 二、登入
- **FR-324-05 入口：** `ommd auth login --provider chatgpt` 與互動 `/login`。選項文字為「Continue with ChatGPT」。會話內登入取消、逾時或失敗只印訊息，會話繼續，帳號不變。
- **FR-324-06 主機識別：** 首次登入前產生 UUIDv4，以 `urn:uuid:…` 保存（0600），之後固定使用。不得由主機名稱、machine-id、帳號或電子郵件推算。
- **FR-324-07 授權請求：** 以系統瀏覽器開啟 `/api/accounts/authorize`，參數依官方 `/sign-in`：
  - PKCE S256；每次重新產生 `state`、`nonce`、verifier。
  - `redirect_uri` 為 `http://127.0.0.1:<port>/auth/callback`，不使用 `localhost`。先開始監聽再開瀏覽器。
  - scope 為 `openid profile email offline_access resource.invoke chatgpt.tokens.use.direct`，`resource` 為 `https://api.openai.com/v1`。
  - 首次註冊另送 `agent_name_hint=ommd`；再次登入改用已保存的 client ID，不送 `agent_name_hint`。
- **FR-324-08 回呼：** 先驗證 `state`。
  - 首次註冊沒有回傳 client ID，或再次登入回傳不同的 client ID → 拒絕。
  - `access_denied` → 結束，不換取 token。
- **FR-324-09 驗證身分：** 以官方 JWKS 驗證 ID token 的簽章、issuer、audience（等於發給的 client ID）、到期時間與 `nonce`。再次登入時，身分須與所選帳號相同。任何一項不符就不寫入憑證，也不影響既有憑證。
- **FR-324-10 沒有訂閱權限：** 回傳的 scope 不含 `chatgpt.tokens.use.direct` 時，登入視為未完成，說明可重新登入並同意，或改用 API key。不送模型請求。
- **FR-324-11 沒有瀏覽器或在遠端主機：** 印出授權網址，並依序說明兩種做法：
  1. **主要：** 在有瀏覽器的電腦執行 `ssh -L <port>:127.0.0.1:<port> <主機>`，再開啟授權網址。說明中填入實際的 port；回呼經轉送送達，流程與本機登入相同。
  2. **備用：** 無法轉送時，貼上瀏覽器最後停留的完整回呼網址（REQ-221 FR-221-03）。提示與 `docs/usage.md` 都要註明這不是 OpenAI 記載的做法。貼上的內容照樣通過 FR-324-08、FR-324-09 的全部檢查。
- **FR-324-12 首次說明：** 登入成功後顯示一次：符合條件的請求會使用 ChatGPT 訂閱額度，對話內容會送到 OpenAI，用量在 https://chatgpt.com/settings/usage 管理。

## 三、憑證
- **FR-324-13 保存：** 帳號存於 `~/.ommd/chatgpt/accounts.json`（lead 2026-12-31 裁決），與 `.credentials.json` 分開（舊版 ommd 改寫後者會丟掉不認得的欄位，並可能蓋掉剛更新的 refresh token）。每組 client ID 與身分各一筆，包含 token、scope、到期時間。同一個電子郵件可能有多筆，不得合併或覆蓋。
- **FR-324-14 多帳號：** 已有帳號時，`auth login --provider chatgpt` 可選擇既有帳號或新增帳號。同時只有一個使用中的帳號，新帳號驗證完成後才切換。`auth status` 列出全部並標示使用中者。
- **FR-324-15 更新 token：**
  - access token 有效 1 小時，refresh token 30 天且每次更新都會換新。到期前更新。`earliest_refresh_at` 未到時不更新，沿用現有 access token；端點以 401 拒絕該 token 時也不更新，顯示原錯誤並提示重新登入。
  - 多個 ommd 程序同時執行時，以檔案鎖確保只有一個更新；取得鎖後先重讀憑證，已更新就直接使用。
  - 新的 access token、refresh token、到期時間與 scope 一次寫入，不得只寫一部分。
  - `invalid_grant`、`refresh_token_expired`、`refresh_token_reused` 等官方列為無法使用的錯誤：清除 token、保留 client ID，提示重新登入。網路錯誤與 5xx 保留憑證。
- **FR-324-16 登出：** 先向官方 `revocation_endpoint` 撤銷，再清除本機 token。撤銷重試後仍失敗時照樣清除，並說明「遠端撤銷未確認，可在 ChatGPT 設定中斷開」。保留 client ID 對應與主機識別，供下次登入。`ommd auth logout --provider chatgpt` 與 `/logout chatgpt` 登出全部 ChatGPT 帳號；不帶 provider 的登出也包含。
- **FR-324-17 不外洩：** NFR-221-01 適用於全部 token、授權碼與含 `id_token_hint` 的網址。token 不放入環境變數，不傳給子程序。

## 四、模型與請求
- **FR-324-18 模型清單：** 查詢 `/v1/models`，讀 `models[]`，只列 `visibility` 為 `list` 者，保留伺服器順序。`--list-models` 印 `chatgpt/<slug>`，`/model` 另顯示 `display_name`。切換帳號後重新查詢。未登入時不列出，也不發請求。
- **FR-324-19 協定：** 使用 REQ-323 第八節，下列不同：

| 項目 | 本供應商 |
|---|---|
| 工具 | 不能放在最上層。全部放進一個名為 `ommd` 的 namespace |
| 工具呼叫 | 回應的 `namespace` 欄位須保存，並在歷史中原樣送回。畫面、權限規則與 hooks 使用原本的工具名稱 |
| 輸出上限 | 不支援 `max_output_tokens`，不送。使用者明確設定時說明一次「ChatGPT 訂閱不支援輸出上限」 |
| 其他不支援的欄位 | 依官方 `/preview-limitations` 清單，一律不送 |
| system prompt | 使用 `instructions`；`input` 不得有 `system` 角色的項目 |

- **FR-324-20 完成：** 只有 `response.completed` 視為成功（FR-323-37）。額度錯誤可能在串流開始後才出現。
- **FR-324-21 錯誤處理：**

| 錯誤 | 行為 |
|---|---|
| `subscription_sharing_usage_limit_exceeded` | 停止，不重試。說明可能是方案或個別應用程式的上限，附用量頁網址。不推測重置時間 |
| `subscription_sharing_user_not_eligible`、`…_route_not_supported`、`chatpass_v2_…` | 停止，不重試，不要求重新登入 |
| `subscription_sharing_unsupported_capability` | 停止，顯示 `error.param`，不重送相同內容 |
| `subscription_sharing_usage_unavailable`、`…_user_unavailable`、503 | 依現行規則有限次重試，保留憑證 |
| `subscription_sharing_invalid_user`、401 | 更新 token 一次後重試一次；仍失敗就提示重新登入 |
| 內容為 `{"detail": …}` | 顯示文字，不當作錯誤代碼 |

- **FR-324-22 不換計費方式：** 任何錯誤都不得自動改用 API key 或其他供應商。使用者自己設定的 `fallbackModel` 依 REQ-174；額度用完屬於不觸發切換的類別。

## 五、顯示與用量
- **FR-324-23 標示：** 使用本供應商時，模型選單與 `/status` 顯示「Using ChatGPT plan」與使用中的帳號。`/usage` 附上用量頁網址。
- **FR-324-24 費用：** `/usage` 顯示 token 用量，費用標為「ChatGPT plan」，不換算金額。`-p` 的 `total_cost_usd` 與 `--max-budget-usd` 依 REQ-034 對沒有單價模型的規則，`costBasis` 為 `unknown`。
- **FR-324-25 說明文件：** `docs/usage.md` 說明登入、額度共用、不支援的功能、preview 狀態，以及 Plus 的五小時上限由所有應用程式共用。

# 非功能需求
- NFR-324-01：登入、憑證更新、模型清單與協定差異各自一個檔；不在 Responses 共用實作內判斷 `chatgpt`，差異以供應商定義表示。
- NFR-324-02：未登入時，不向 OpenAI 發出任何請求。

# 驗收標準
01～15 與 17 以本機假 OAuth 與假 Responses 伺服器在 `cargo test` 執行，只用假 token。16 需要真實帳號。

| AC | 對應 | 步驟與預期 |
|---|---|---|
| 01 | 04、07 | 首次登入 → 授權網址含全部必要參數，`client_id=dynamic_agent_client`；換 token 時用回呼發給的 client ID |
| 02 | 07、14 | 再次登入同一帳號 → 使用已保存的 client ID 與相同的主機識別，沒有 `agent_name_hint` |
| 03 | 08、09 | `state` 錯誤、缺少 client ID、`nonce` 錯誤、簽章錯誤、audience 錯誤、token 已到期，各測一次 → 拒絕；既有憑證逐位元不變 |
| 04 | 10 | scope 缺少 `chatgpt.tokens.use.direct` → 說明原因；模型端點收到 0 個請求 |
| 05 | 15 | 兩個程序同時遇到即將到期的 token → 更新端點只收到 1 個請求，兩者都成功 |
| 06 | 15 | 更新回 `invalid_grant` → token 清除、client ID 保留、提示登入。更新回 503 → 憑證不變 |
| 07 | 16 | 登出 → 撤銷端點收到 refresh token；本機 token 已清除。撤銷一直回 500 → 仍清除，並說明未確認 |
| 08 | 13、14 | 兩個身分使用相同電子郵件 → 兩筆都保留，切換後送出正確的 token |
| 09 | 18 | 清單含 `visibility` 為 `hide` 的模型 → 不列出，其餘順序不變 |
| 10 | 19 | 含工具的請求 → 最上層 `tools` 只有 namespace；沒有官方列為不支援的任何欄位；下一個請求的 `function_call` 保留 `namespace` |
| 11 | 19 | 權限規則 `Bash(ls *)` 與 PreToolUse hook → 收到的工具名稱是 `Bash`，不含 namespace |
| 12 | 20、21 | 串流途中回 `response.failed` 與 `usage_limit_exceeded` → 只有 1 個請求，顯示用量頁網址，結束碼非 0 |
| 13 | 01、22 | 同時設定 `providers.openai` 的假 API key，訂閱回額度用完 → 該金鑰不出現在任何請求 |
| 14 | 02、03 | 在使用者層寫 `providers.chatgpt.baseURL` 與 `apiKey` → 忽略並警告。專案設定 `model: "chatgpt/x"` → 依 FR-323-09 忽略 |
| 15 | 17 | 完成登入、對話、更新、登出後，以假 token 搜尋輸出、日誌、會話檔、子程序環境 → 0 筆 |
| 17 | 11 | 沒有瀏覽器時登入 → 先列 `ssh -L`（含實際 port），再列貼上，並有「不是 OpenAI 記載的做法」的說明。貼上正確網址 → 登入成功；貼上 `state` 錯誤的網址 → 拒絕，憑證不變 |
| 16 | 全部 | **真實帳號（PM 上報使用者後執行）：** 登入 → 列出模型 → 執行一次 Read 與 Bash → 等 token 到期後再送一次 → 登出後送出失敗。另以貼上回呼網址登入一次；OpenAI 不接受就移除 FR-324-11 的備用做法 |

# 現況（2026-12-31）
- main（`30f701c36`）只把 `chatgpt` 列為保留 id；本 REQ 的功能尚未合入。
- 以上行為在未合入分支 `SA-366-swe-20262787`（`009b09627`）核對，未跑測試，未以真實帳號驗證。

# 裁決紀錄（PM 2026-12-24）
| OQ | 項目 | 說明與裁決 |
|---|---|---|
| OQ-1 | 供應商 id 用 `chatgpt` | REQ-221 原暫定 `openai`。同一 id 兼用訂閱與 API key 時，額度用完或登出後可能不知不覺改用付費的 API key。**裁決：** 分成兩個 id。 |
| OQ-2 | 貼上回呼網址 | 官方對遠端主機的說明是在本機登入後搬移憑證，沒有提到貼上回呼網址。貼上時送出的請求與正常流程相同，但不是官方記載的做法。**裁決：** 保留為備用；遠端主機以 `ssh -L` 轉送為主，並註明貼上不是 OpenAI 記載的做法（FR-324-11）。憑證搬移第一版不做。 |
| OQ-3 | 真實帳號驗收 | 需要一個 Plus 或 Pro 帳號。**裁決：** AC 01～15 與 17 通過即可合入，README 標為「未實測」，AC-16 通過後才改為「可用」。 |

# 不在範圍
API key（REQ-323）、Codex app-server、WebSocket 傳輸、網頁搜尋等供應商代管工具、憑證搬移命令、付費或遠端代管的情境。

# 變更紀錄
- 2026-12-31：回填 SA-366 裁決（依分支 `009b09627` 核對）：FR-324-01／03／05／13／15／16 補帳號檔位置、`has_custom_provider`、`earliest_refresh_at`、context 上限、專案設定限制、會話內失敗、登出全部帳號；新增「現況」節。
- 2026-12-24：FR-324-03 的鍵名隨 REQ-323 改為 `capabilities`。
- 2026-12-24：PM 採用；FR-324-11 改為 `ssh -L` 為主、貼上為備用，新增 AC-17。
- 2026-12-24：初版（SA-366）。
