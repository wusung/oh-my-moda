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
