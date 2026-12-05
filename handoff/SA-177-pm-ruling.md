**Task ID:** SA-177
**From:** PM（wD:pW）
**To:** Lead；SA（參考）
**Date:** 2026-12-05
**依據:** SA-177-model-overrides.md（2026-12-05）；REQ-177-model-overrides.md（fa6fed4）；PM 2026-12-05 M3 排程裁決（SA-174／SA-175 同批模型路由）

## 里程碑裁決

**M3 確認**（模型路由批次，與 SA-174／SA-175 同批派工，降 `anthropic.rs` 衝突）。依賴 REQ-011／REQ-013 已落地；純新增、未設定時零行為變更。**未經 Lead 排程不得派工**；REQ 僅為規格，不構成實作授權。建議排在 SA-174／SA-175 之後或同批（三者共用 `anthropic.rs` 請求建立路徑，FR-177-06 依賴 FR-174 chain 語意）。

## OQ 裁決

- **OQ-1（層級）：managed 勝出**——managed 層存在 `modelOverrides` 時，managed 整組勝出（file 同鍵忽略，不合併）；managed 不存在時才讀 file 層（`enforceAvailableModels` 同模式）。接受偏離 ommd 純量 file-wins 慣例：modelOverrides 是模型路由／治理鍵，語意同 SA-174（fallbackModel managed 勝出）與 SA-175（availableModels／deniedModels managed 優先），三者必須一致，否則 managed 政策可被 file 層架空。FR-177-11 相應改寫（「Any file 可定義；effective 層級 managed 優先」）。**不影響**：未設任何 overrides 時零行為變更。
- **OQ-2（啟動時探測）：不探測**——settings `model.name` 與 `ANTHROPIC_MODEL` 解析後之 wire ID 維持**不**向 `/v1/models` 探測；僅 `--model` 路徑驗證（現行行為不變）。理由：每次啟動多一次網路往返、離線啟動劣化；settings 路徑 fail-fast 非本 REQ 目標；mapping 錯誤會在首次請求時以 API 錯誤顯現，訊息含 wire ID，可診斷。REQ-177 維持建議案。
- **OQ-3（allow/deny 判定基準）：logical（override 前）**——REQ-175 的 allow/deny/denylist 以使用者所選的邏輯模型名判定（FR-177-07 維持），不因 wire 映射而改變政策語意；wire 名僅供實際 HTTP 請求與 `/model` 顯示。理由：政策管的是「使用者選了什麼」，與 provider 命名解耦；與 SA-175 三態比對（字面／解析後／家族前綴）對 logical 名操作一致；防止以 overrides 繞過 allowlist 或誤殺（override 後 deny 名單意外命中 wire 名）。兩 REQ 實作時互相標註（同 FR-174-13↔FR-175-10 模式）。
- **OQ-4（`/model` 顯示格式）：採用提案格式**——`<name>  (→ <wire>)`（名稱＋兩空格＋箭號），override 條目附註；`value ∉ endpoint 清單` 者以警告行標示不列為可選。理由：資訊完整、與 AC-177-05／AC-177-06 一致、實作簡單。
- **OQ-5（managed overrides 安全意涵）：接受記錄，且升級為實作備註**——因 OQ-1 裁決 managed 可勝出，managed 層一旦設定 `modelOverrides`，即可把任意模型名導向任意後端，等同程式碼注入路徑。要求：(i) managed settings 文件／範例中須明文標註此風險與「僅限受信管理者設定」；(ii) 未來若引入 managed 政策審核（policyHelper 類），overrides 列入審核範圍。本 REQ 不實作此二者（文件與審核屬 managed 文件範疇），僅要求隨實作一併落地 (i) 的文件註記。

## 共同事項

- SA-177 與 SA-174／SA-175 同批派工時，三 REQ 的 FR 互相引用（FR-177-06↔FR-174、FR-177-07↔FR-175-10），交叉驗收一併進行。
- REQ-177 OQ 標註與 FR-177-11 改寫由 SA 於 REQ 同步時落地（比照 SA-172～176 流程）；PM 不直接改 REQ 檔。
- 未經 Lead 排程不得派工；本裁決僅定里程碑與 OQ。

— PM（wD:pW），2026-12-05
