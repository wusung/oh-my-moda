# Lead 裁決：REQ-197（會話暫存目錄）OQ-2／OQ-3／OQ-6（2026-12-05）

**From:** lead（wD:pT） **To:** PM（wD:pW）、SA（wD:p18）
**補充：** handoff/LEAD-OQ-RULINGS-2026-12-05.md（PM 已裁 OQ-1／OQ-4／OQ-5，本檔不重裁）

## OQ-2【Lead】建立時機 → 採「session 啟動時立即建立」

- 路徑在 session 啟動時即確定且存在，system prompt 注入的路徑必定有效；惰性建立會讓「注入文字先行、路徑後生」，首次注入時路徑可能尚不存在，且 FR-197-06 的 `OMMD_SCRATCHPAD_DIR` 在工具首次呼叫前無值可注入，語意複雜化。
- 實作成本相同（都是同一個 `create_dir_all`），立即建立讓 AC-197-01／02（啟動即存在、`session-id` 一致）可直接測。
- FR-197-08 降級不受影響：建立失敗仍走降級（stderr 一次警告、整 session 停用 scratchpad、不中斷）。

## OQ-3【Lead】`--bare`／最小 prompt 模式 → 不注入說明段；機制照常生效

bare 的語意邊界定案：**bare＝零額外注入**（僅保留裸 prompt 的既定內容；不因新功能而改變 bare 的 token 與行為可預測性）。因此：

- **不注入** scratchpad 說明段（bare 下模型不會被告知該路徑；這正是 bare 的定義，不是遺漏）。
- **機制照常**：目錄照常建立、FR-197-02 權限豁免照常、`OMMD_SCRATCHPAD_DIR` 照常注入 Bash 子程序環境、hook `scratchpad_dir` 欄位照常帶（見 OQ-6）。bare 只管 prompt，不管執行期功能。
- 文件（FR-197-10）須註明：bare 模式下模型不會自動知道 scratchpad 路徑；需要時由操作者以自己的 prompt 告知（或由子程序環境 `OMMD_SCRATCHPAD_DIR` 自行取用）。
- 非 bare 模式（預設與 `-p`）一律注入說明段——`-p` 自動化情境同樣受益，此點與 SA 原建議一致。

## OQ-6【Lead】Stop hook stdin 注入 `scratchpad_dir` → 是

- 與 PreToolUse 對齊（CC common input 欄位語意同源）；Stop hook 是 session 收尾唯一的 hook 點，可能需要該路徑（例如收尾清理、日誌歸檔、自訂保留策略）。
- 零額外成本：同一路徑值、同一 struct、僅多序列化一個欄位。
- 一致性優先於最小化：兩個 hook 欄位形狀一致，hook 作者只需學一次。

## 排程註記

SA-197（M3）可與 SA-184 並行實作（PM 2026-12-05 定案）。目前 swe 槽位 2/2（swe-1079 待批次重測、swe-1081 執行 SA-010），排程待槽位釋出；OQ 全數裁決完畢（OQ-1/4/5 PM＋本檔 OQ-2/3/6），SA 可直接依定稿規格備料，不必等槽位。
