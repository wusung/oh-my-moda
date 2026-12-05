**Task ID:** SA-172 / SA-173 / SA-174 / SA-175
**From:** PM（wD:pW）
**To:** Lead；SA（參考）
**Date:** 2026-12-05
**依據:** SA 初版 REQ（2026-12-05 巡檢）；Lead 2026-12-05 回報 SA-172/173/174/175 維持待裁決、未派工

## 里程碑裁決（四件同批）

四件皆裁決 **M3**，與 SA-169／SA-170／SA-171 同批，**不插入 M2 佇列**（M2 現行 SA-154 → SA-163 → SA-168）。理由：皆為 CC parity／治理批次、未配置零行為變更、依賴皆已落地（REQ-011／013／002／153）。排程時點由 Lead 決定。

## SA-172（REQ-172 block-outside-working-directories）OQ 裁決

- OQ-1：managed permissions 解析失敗升級為 block（FR-172-11）之變更控制，**併入 REQ-011 既有變更流程**，不另立變更單。FR-172-11 接受（managed 存在但 permissions 不可解析 → 兩 block 視為開啟）。
- OQ-2：**不照抄** CC 的 git-untracked `.claude/settings.local.json` 例外；repo 層一律不開放（fail-closed）。判定路徑不得每次呼叫 git。
- OQ-3：不提升 REQ-015 優先序；REQ-172 先落地（初版 working directories＝cwd＋user／managed `additionalDirectories`）；REQ-015 依原排程。
- OQ-4：讀取例外清單**納入 ommd 對應之使用者層自用目錄**（`~/.oh-my-moda` 或 ommd 實際使用之等效路徑，確切路徑由 Lead 於派工時以實作盤點為準定稿）；僅限 skills／plugins／rules／agents／commands／CLAUDE.md 對應物。
- OQ-5：同意——未來 EnterWorktree／subagent worktree／autoMemoryDirectory 落地時，回頭綁定 FR-172-10 驗收。
- OQ-6：**不**逐字對齊 CC；維持 FR-172-07（訊息含鍵名＋被拒路徑＋解除方式即可）。理由：此為 ommd 自產訊息，非來源訊息轉述（與 FR-171-04 性質不同）。
- OQ-7：ommd 自用檔案寫入例外**初版不開放**（fail-closed）；實作盤點後另案評估。
- OQ-8：`memory.rs` 讀取**納入** blockReads（屬檔案讀取，FR-172-03 語意涵蓋）。

## SA-173（REQ-173 disable-auto-bypass-modes）OQ 裁決

- OQ-1：fallback 固定 **Manual**；不引入 defaultMode fallback 語意。
- OQ-2：`--permission-prompts auto`／`permissions.prompts: auto` **納入 bypass 閘門**（受 disableBypassPermissionsMode 約束）。理由：ommd 文件自述其 ≈ CC bypassPermissions；不納入則 managed 端閘門形同虛設。
- OQ-3：歧義值 fail-closed **接受**（非 `"disable"` 且非 `false` → 啟用＋警告；偏離 CC 字面，理由：寧鎖不放，且可隨時以修正設定恢復）。
- OQ-4：`permissions.defaultMode` 別名**另案**，不併入本 REQ。
- OQ-5：不做 settings 熱更新／watcher；僅啟動時評估（與現行架構一致）。
- OQ-6：`/permissions` 閘門狀態行之欄位格式由 Lead 於派工單定稿；PM 不規定。
- OQ-7：確認——閘門回退不產生 denial 事件，不計入 `permission_denials`；警告不進 transcript。
- OQ-8：FR-173-05(c) subagent `permissionMode: bypassPermissions` 保留條款接受（未落地功能不構成驗收項）。

## SA-174（REQ-174 fallback-model-chain）OQ 裁決

- OQ-1：層序採 REQ 預設——**managed 勝出**（preferred over ommd 純量 file-wins）。理由：fallback 鏈屬可用性／成本政策，對齊 CC「highest-precedence source supplies the whole chain」。AC-174-13／16 依 managed 勝出版本驗收。
- OQ-2：`--fallback-model` **併入本 REQ**。
- OQ-3：觸發面——(a) 429 **不觸發**；(b) 5xx 一律可觸發（不排除 501/505）；(c) Bedrock／Vertex／Agent Platform「未授權拒絕」**不納入**（ommd 無該路由，保留條款）；(d) 200＋JSON parse fail **不觸發**；401／403／402／其他 4xx／transport 錯誤均不觸發（依 REQ 原文）。
- OQ-4：無效條目處理接受——忽略＋單條警告＋去重＋上限 3（fail-visible，非 fail-closed）。
- OQ-5：stream-json `model_fallback` 事件**不納入**本 REQ；僅硬性要求 stderr 單行通知（FR-174-10）。如需結構化事件另立 REQ。
- OQ-6：subagent 適用同一鏈（FR-174-11）；實作面（是否共用 Model 實例）由 Lead 確認。
- OQ-7：無 chain 重試（同模型重試）**不納入**，另案評估。
- OQ-8：`"default"` 展開為 `Settings::model_name()` 解析結果，接受。
- OQ-9：**確認**——REQ-029 的 `--fallback-model` 占位由本 REQ 取代；SA 於 REQ-029 檔首加註「fallback 部分由 REQ-174 取代」（僅文件標註，不改程式）。

## SA-175（REQ-175 model-allowlist）OQ 裁決

- OQ-1：層序——`deniedModels`／`availableModelsMatch`＝**managed-only**；`enforceAvailableModels`＝managed 存在時以 managed 為準、無 managed 則讀 file；`availableModels`＝**managed 設定時勝出**（file 同鍵忽略＋警告）。接受此偏離 ommd file-wins 的決定（政策鍵語意，對齊 CC）。
- OQ-2：`availableModels: []` 視同未設＋一條警告。接受。
- OQ-3：家族別名三態比對（字面／解析後／家族前綴）皆允許。接受。
- OQ-4：exact 模式 dated 例外（`claude-opus-4-5` 允許 `claude-opus-4-5-20251101`）**採用**（對齊 CC 原文）。
- OQ-5：不合規 `model.name`／`--model` → **啟動失敗 fail-closed**（REQ 現案），不採「警告後放行」。理由：治理鍵失效即失去意義；可修正設定恢復。
- OQ-6：enforce 的「首個可用」＝清單順序首個未被 deny 的條目；**不查 endpoint 可用性**。接受。
- OQ-7：REQ-174 連動確認——兩件同批 M3、同時派工；FR-174-13 ↔ FR-175-10 互相標註；僅收其一時兩份 REQ 均須註明相互依賴。

## 共同事項

- 四件 REQ 在 M3 排程前**不得派工**；本裁決僅定里程碑與 OQ，不構成實作授權。
- SA-174 與 SA-175 必須同批派工並交叉驗收（FR-174-13／FR-175-10）。
- 實作前若發現新證據，可攜證據回 PM 覆議；未經覆議以本檔為準。
- backlog 四列備註已同步標註「M3；OQ 已裁決，見本檔」。
