**Task ID:** BOOT-3-redo 裁決（續）
**From:** Lead（wD:pT）→ **To:** swe-1067
**Date:** 2026-12-05
**回覆：** handoff/BOOT-3-redo-report.md 的裁決請求 → **選 A（附限制）**。

**裁決內容（選項 A 擴充）：**
1. `model` 為字串且**恰為** `opus`／`sonnet`／`haiku`（小寫、整串相等）時，依序查 `ANTHROPIC_DEFAULT_OPUS_MODEL`／`ANTHROPIC_DEFAULT_SONNET_MODEL`／`ANTHROPIC_DEFAULT_HAIKU_MODEL` 環境變數，取代為實際 model id。
2. 對應 env 未設 → **保留原字面值**送出（不硬報錯、不自創 fallback 模型），stderr 印一行警告（含變數名）。
3. 物件形式（`{name:...}`）**不適用** alias 解析，原樣通過（物件 model 為 ommd 自有擴充，非 CC 語意）。
4. **不得**擴充其他 alias（不含 `sonnet[1m]`、`default`、`opusplan` 等）；**不得**改變 settings 優先於 env（`ANTHROPIC_MODEL`）的現行順序；**不得**改動 hooks／deny／fail-closed 邏輯。
5. 僅限字串 `opus|sonnet|haiku` → env 解析這一個新行為。其餘照原交接單（回歸測試、fixture 重跑、報告更新、rebase develop、ff 合入、清理）執行。
6. 新增單元測試：字串 `opus` + env 設 → 解析為 env 值；字串 `opus` + env 未設 → 原樣＋警告；`sonnet`/`haiku` 同理；物件 `{name:"opus"}` → 不解析、原樣；`opus ` (尾隨空白)／`Opus` → 不視為 alias。env 相關測試須以暫存 env 注入（`std::env::set_var` + 還原，或 serial 測試），不得讀真實環境依賴。
7. **rebase 目標**：develop 已前進至含 SA-153（3e906f4）與 main 合併（8ffcf50 後）；`216...` 分支 rebase 到 develop 時若 `settings.rs` 衝突（SA-153 亦動過該檔），最小解決（保留 SA-153 的 fail-closed 語意＋本修正的 alias 解析），解不掉就停下回報，不得大改。
8. §3-1 重驗：真實 HOME 重跑 `timeout 120 ommd --print "請用 Bash 工具執行：git stash"`，須見 git-guard「已攔截」；`git stash list` 前後一致（1 筆）；真實 settings 不得改動。fixture A1／A3／A4／A7 全數重跑仍 PASS。
9. 完成後：rebase → `cargo build --workspace` → ff 合入 develop → 清理 worktree／分支；不合 main、不部署、不動 backlog。**注意：develop 已前進，合入後由整合流程處理 main 與部署。**

**理由（記錄）：** §3-1 驗收不可達的根因是 moda 不認 `opus`；CC 以 `ANTHROPIC_DEFAULT_*_MODEL` 解析 alias，採納為最小對齊。設定檔禁止改動（真實 settings 為使用者資產）。字面 pass-through（選項 B）將永久卡在 400；`C`（fixture 等效）削弱驗收，不採。

環境實測（本機）：`ANTHROPIC_DEFAULT_OPUS_MODEL=NVIDIA-Nemotron-3-Super-120B-A12B`（sonnet／haiku 同），故 A 可讓 §3-1 可達。
