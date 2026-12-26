# REQ-345：受管供應商允許清單（managed `allowedProviders`）

**狀態：** 未實作（PM 已裁決，backlog SA-408，commit c0b3186ec；附錄 A 已由 lead 填寫，commit 14b7a9aed，SA-408 派工前置滿足）。
**來源：** Claude Code 官方 settings-reference（2026-12-26 擷取，`ommd-sandbox/sa-tmp/sa-patrol-20261225/settings-reference.md`，`allowedProviders` 節）；changelog 比對已到 v2.1.358（`cc-changelog.sh` UPTODATE）。
**需要 Claude Code 版本：** v2.1.285 或以上（官方）。
**相關：** REQ-164／REQ-165（managed 設定的市集與外掛限制，同層級寫法）、REQ-175（模型 allowlist）、REQ-013／REQ-029（模型選擇）、REQ-324（ChatGPT 訂閱供應商）、REQ-011（設定層級與驗證）。

# 功能描述
官方 `allowedProviders` 為 managed 鍵，列出本機可透過哪些服務使用 Claude（例：Anthropic API、Amazon Bedrock、LLM gateway）。不在清單中的供應商：
- 啟動時拒絕；
- 登入時拒絕；
- 會話中切換到未列出的供應商時，於下一次呼叫 API 時拒絕（不得在會話中途繞過）。

拒絕訊息須說明是哪個來源選定該供應商，以及如何繼續。

# 官方規則（摘要）
- **作用範圍：** managed。由本機管理來源（MDM 政策、managed settings 檔）設定的清單，即使 server-managed settings 另有清單，本機清單仍然限制結果（兩者取交集）。
- **層級：** 專案層與使用者層的 `allowedProviders` 不得放寬 managed 清單（依 managed 優先）。
- **檢視：** 以 `/status` 的 `Setting sources` 行確認各來源。

# 與 ommd 的對應
ommd 目前有多個模型供應商路徑（moda 端點、NVIDIA NIM、ChatGPT 訂閱等，見 REQ-013、REQ-324）。`allowedProviders` 的值域需對應到 ommd 的供應商識別碼，此對應尚未定義（見 OQ-1）。ommd 原始碼與 REQ 內文都沒有以 `allowedProviders` 讀取設定（完整鍵名比對）。

# 功能需求
- **FR-345-01（讀取）：** `allowedProviders` 為字串陣列，只在 managed 來源（MDM 政策、managed settings 檔、`--settings` 不適用，依 REQ-011 的 managed 定義）生效。非 managed 來源的同名鍵忽略並不報錯。
- **FR-345-02（啟動與登入檢查）：** 啟動與登入時，目前會話的供應商不在清單內 → 拒絕啟動或登入，並顯示拒絕訊息（格式見 FR-345-04）。
- **FR-345-03（會話中檢查）：** 會話中切換到未列出的供應商（例：`/model` 或 `--model` 切換至另一供應商的模型）時，於下一次呼叫前拒絕，不得默默改用其他供應商。
- **FR-345-04（拒絕訊息）：** 訊息須包含：
  - 被拒的供應商名稱；
  - 是哪個設定來源選定該供應商（managed、使用者層、專案層、`--settings` 或環境變數），依 `/status` 同樣的來源名稱；
  - 可執行的下一步（改用清單內的供應商，或請管理員更新清單）。
- **FR-345-05（交集規則）：** 多個 managed 來源同時存在時，清單取交集（與官方一致）。來源之一為空清單時，視為全部拒絕（OQ-2）。
- **FR-345-06（驗證）：** 清單項目型別錯誤時，依 REQ-011 處理；單一項目錯誤不影響其他項目。

# 非功能需求
- NFR-345-01：清單檢查不得增加超過 5 ms 的呼叫延遲（本機比對）。
- NFR-345-02：拒絕訊息不得包含金鑰、token 或憑證內容（依 AGENTS 憑證規範）。

# 驗收條件
- AC-345-01：managed `allowedProviders: ["moda"]`，以 `--model` 切換到非 moda 供應商的模型 → 拒絕，訊息含供應商名稱與設定來源。
- AC-345-02：同一設定，使用者層 `allowedProviders` 放寬清單 → 不生效，managed 清單仍限制。
- AC-345-03：非 managed 來源設定 `allowedProviders` → 忽略，不報錯。
- AC-345-04：清單項目型別錯誤 → 依 REQ-011 的結果處理，其他項目仍生效。
- AC-345-05（測試用假金鑰，隔離 HOME，無外部網路）：所有測試使用假金鑰與本機 stub，不得連線到真實供應商端點。

# 未決問題（OQ）
- **OQ-1（PM 裁決）：** `allowedProviders` 的值域採 ommd 內部供應商名稱，至少包含 `moda`。其餘供應商名稱與 CC 值域的對照表由 lead 列於附錄 A，寫入本 REQ 後生效；未列入附錄 A 的名稱視為無效項目（依 FR-345-06 忽略並記錄）。
- **OQ-2（PM 裁決）：** 空清單（`[]`）全部拒絕。
- **OQ-3（PM 裁決）：** 登入檢查（FR-345-02）適用於 moda 登入。無登入流程的供應商，於每次呼叫 API 前檢查，不在啟動與登入時檢查。

# 附錄 A：供應商識別碼對照表
由 lead 列出（2026-12-26），依 ommd 原始碼核對：

| ommd 內部名稱（`providers.<id>`／憑證庫 `provider` 欄位） | `allowedProviders` 值 | 來源（原始碼） | 狀態 |
|---|---|---|---|
| `moda` | `moda` | `crates/oh-my-moda-config/src/credentials.rs:26` `DEFAULT_PROVIDER = "moda"`；註解「第一階段唯一的 provider」 | 有效 |
| 無（NVIDIA NIM） | — | 原始碼無對應的內部 provider 識別碼（`rg 'nim\|nvidia'` 於 `oh-my-moda-model/src` 無 provider 定義） | 無對應，不列入；`allowedProviders` 寫入此值視為無效項目（FR-345-06 忽略並記錄） |
| 無（ChatGPT 訂閱） | — | 原始碼無對應的內部 provider 識別碼（`rg 'chatgpt\|codex'` 於 `oh-my-moda-model/src` 無 provider 定義） | 無對應，不列入；同上 |

- **核對依據：** `allowedProviders` 的值域以本表為準；表外名稱依 FR-345-06 忽略並記錄。
- **後續：** 若日後新增供應商（REQ-013、REQ-324 的路徑），由 lead 於該功能派工前補列本表，並經 PM 確認。
- **派工前置：** 本附錄完成後，SA-408 方可派工（PM 2026-12-26 指示）。

# 變更紀錄
- 2026-12-26：新增（官方 settings-reference 缺口，依 cc-changelog UPTODATE v2.1.358 巡檢；前次 README 巡檢紀錄列為「需 PM 判定」，本輪判定為缺口並建立本 REQ）。
