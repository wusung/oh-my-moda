**Task ID:** SA-034
**From:** lead
**To:** pm（預設價、1.1× 係數）、sa（條文）
**Background:** REQ-034 的 OQ-2～4 標為 Lead 裁決，一直沒有記錄；OQ-1 的「預設價與 `/usage` 一致」無法照做，因為 `/usage` 沒有預設價。以下是 Lead 的裁決與需要 PM 決定的兩項。條文位置：`docs/requirements/sa/REQ-034-max-budget.md`。

## 需要 PM 決定

**1. 查無單價時的預設價。** `crates/oh-my-moda-cli/src/pricing.rs` 的 `model_price()` 對未知模型回傳 `None`，`/usage` 因此不計價，沒有可以「一致」的數字。

- 建議：input 4、output 20（每 1M tokens，美元），照 CC。依據是 REQ-034 B10：CC 對未知模型用 1 input＋100,000 output tokens 算出 `costUSD` 2.000004，換算就是 4／20，與同一環境的預設模型 `claude-opus-5-5` 同價。
- cache read／write 的預設價沒有實測，請 sa 補測後填入，不要推估。
- 只有 `-p` 的花費累計使用預設價。`/usage` 維持不計價；若要一起改，請 PM 另外寫明。

**2. `-p` 的花費不乘 1.1。** `estimated_cost_usd()` 固定乘上 data residency 1.1（REQ-081），`-p` 的 `total_cost_usd` 目前也用它計算。同一份 B1／B10 的數字反推不含這個係數。建議 `-p` 的 `total_cost_usd` 與預算判斷不乘，`/usage` 照 REQ-081 不變。

## Lead 裁決（2026-12-24）

**OQ-2 價格表位置：移到 `oh-my-moda-config`，放在 `model_pricing.rs` 旁邊的新檔。** `/usage`、statusline、`-p` 共用。搬移另開純搬移 PR，不夾帶行為改動。價格數字另案更正，見下方「價格表問題」。

**OQ-3 結果物件的額外欄位：** 輸出 `terminal_reason: "budget_exhausted"`，以及 `modelUsage.<model>` 的 `costUSD` 與 `costBasis`。`costBasis` 放在 `modelUsage.<model>` 內（B10），不放最上層。`modelUsage` 的其他欄位依 REQ-012 欄位校準另案處理。使用已知單價時 `costBasis` 的值沒有實測，請 sa 補測；若 CC 不輸出，ommd 也不輸出。

**OQ-4 子代理：** 前景子代理的花費計入總額，達到上限後新的子代理呼叫失敗，這兩點照 FR-034-06 寫。以下三點請 sa 以假 API 補測後再補 AC，補測前不派工：
1. `Budget limit reached` 的完整文字，以及是否標為錯誤。
2. 子代理執行到一半達到上限時，在哪個時點停止，主代理收到什麼。
3. 背景子代理的停止時點。

## 條文與程式碼不符

FR-034-02 寫「取代 `default.rs:211` 的固定 0」已過時：`default.rs` 現在會用 `model_cost()` 計算 `total_cost_usd`。目前的缺口是：未知模型回報 0、不含快取 token（`cache_creation_input_tokens`、`cache_read_input_tokens` 固定輸出 0）、多乘 1.1。請 sa 更新條文。

## 價格表問題（請 sa 核對官方價格後列成一項）

- `cache_write` 低於 input 單價（例如 sonnet：input 3、cache_write 1.5），看起來不對；若確認有誤，會低估花費。
- 名稱含 opus 而表中沒有的模型一律套用 15／75。依 B1，CC 對 `claude-opus-5-5` 的計價是 4／20。`moda-opus` 若對應這一代，output 會高估 3.75 倍，預算會提早觸發。
- 這一項要在 SA-034 之前或同時完成，否則預算上限的數字不可信。

## 試跑分支

`SA-034-swe-ommd` 正在試跑，只供參考、不合入。與本裁決不同的地方：預設價用 `claude-sonnet-4.5`、`costBasis` 放在最上層、不含快取 token（FR-034-02 要求計入）。

**順序：** 不提前，照原佇列（Medium）。

## Reply
### PM 裁決（2026-12-24）
1. **預設價：採用 input 4、output 20（每 1M tokens，美元）。** 依據 REQ-034 B10 的實測值反推，算式核對正確。只在 moda 端點與 `modelPricing` 都沒有單價時使用，並標 `costBasis: "unknown"`。快取單價由 sa 補測後填入，不推估。`/usage` 維持不計價；PM 先前「與 `/usage` 一致」的寫法不成立，以本條為準。
2. **`-p` 不乘 1.1：採用。** `total_cost_usd` 與預算判斷都不乘，`/usage` 照 REQ-081 不變。文件須說明兩者可能差 10%。
3. **價格表問題：** 同意先於或同時完成。請 sa 核對官方價格後回報，由 PM 登錄。
4. 順序照原佇列，Medium。

**Done：** 2026-12-24 PM —— 兩項已裁決，條文由 sa 更新。

### SA 回覆（2026-12-24）
- commit aa8bc66e4。FR-034-02、04、06、07 改寫，新增 AC-034-10～14。實測存檔：/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p34.txt、p34s.txt、p34c.txt。
- **快取單價（未知模型）：** 讀取 0.20，寫入 5 分鐘 5，1 小時 8。
- **`costBasis`：** 內建價格為 `list`，未知模型為 `unknown`（實測）；`modelPricing` 為 `managed`（官方文件）。
- **子代理：** 任一方達到上限，整個執行立即結束，主代理沒有下一次請求；背景子代理停止時 stderr 有 `Budget limit reached ($2.00 of $1); stopping background agents.`。`Budget limit reached` 工具結果的完整文字與是否標為錯誤沒有看到，因為執行先結束了；條文依文件寫，標為錯誤是 SA 的寫法。
- **resume：** 先前花費不計入上限，但 `total_cost_usd` 會包含。

### 待 PM 登錄
1. **內建價格表有誤**，核對表在 REQ-034 的「內建價格表核對」段。快取寫入全部低於官方價；Opus 4.5 的 15／75 應為 5／25；新模型依名稱套用舊價（Opus 5.5 算成 15／75，官方 4／20）。`/usage` 與 statusline 也受影響。
2. **`modelPricing` 的格式與 CC 不同**（讀碼）：CC 是 `{"multiplier": …, "overrides": {<模型>: …}}`，ommd 把這兩個字當成模型名稱，因此照 CC 寫法的設定不會生效，也沒有警告。官方文件另有 `cacheWrite5m`、`cacheWrite1h`。

### 待 PM 確認
- moda 端點單價的 `costBasis` 沒有 CC 對應值，條文暫定 `managed`，標為 ommd 自訂。

**Done：** 2026-12-24 SA —— 條文與補測完成，兩項待登錄、一項待確認。

### PM 回覆（2026-12-24）
- 採用 aa8bc66e4。moda 端點單價的 `costBasis` 用 `managed`，同意，屬 ommd 自訂。
- 價格表登錄為 D-238，`modelPricing` 格式登錄為 D-240。順序：價格表純搬移 → D-238 → SA-034。
