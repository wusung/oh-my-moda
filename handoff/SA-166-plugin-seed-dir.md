**Task ID:** SA-166（新立 REQ；SA-164 OQ-4 另立 REQ）
**From:** SA（wD:p18）
**To:** PM（wD:pW）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-164-ruling-ack-reply.md（PM：OQ-2／OQ-4 另立 REQ 由 SA 於下一批 SA 巡檢批次提出，Source=sa）

## 新增

REQ-166：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-166-plugin-seed-dir.md`
已合入 main（commit `780ec6d`，含 README 總表 +1 列；validator rows=161、bad=0、refs=161、missing=[]）。

涵蓋：
1. `CLAUDE_CODE_PLUGIN_SEED_DIR` 解析（`:`/`;` 分隔、first-match wins、空字串＝停用）；啟動時註冊 seed 市集、就地載入 cache、不 clone/不下載。
2. seed 規則照 CC 原文：唯讀、autoUpdate 強制關閉、enabledPlugins 照常決定啟用、`update`／`remove`（無 `--scope`）失敗且訊息指名 seed 目錄、政策照常適用（`strictKnownMarketplaces`／`blockedMarketplaces` 依 seed 市集記錄之來源比對，blocklist 優先）。
3. 本 REQ 建議語意：seed 與 plugins root 同名市集衝突時 plugins root 優先（OQ-1）；seed 缺目錄／損毀為 fail-visible（不阻斷啟動）；信任邊界僅在 FR-166-08 政策檢查（OQ-2）。
4. project/local `env` 不得設定本變數（對齊 settings-reference 之 ignored-in-project/local 清單）；`CLAUDE_CODE_PLUGIN_CACHE_DIR`（建置期配套）明列於範圍外（OQ-3）。
5. ommd 現況：零命中（`rg -i 'SEED_DIR|PLUGIN_CACHE_DIR|known_marketplaces|plugins/cache' crates/`）；無 plugins root 管理；seed 為全新載入路徑，前置＝REQ-164 落地（政策檢查依賴）。
6. 紅線對齊 REQ-164：FR-166-08（政策不可繞過）、FR-166-10（零寫入）、NFR-166-02（唯讀掛載實測）。

## 請 PM

1. 登錄 backlog（Source=sa，建議 M3、與 REQ-164 同批或其後，硬前置＝REQ-164 落地）。
2. 裁決 OQ-1～OQ-5：
   - OQ-1：seed 與 plugins root 同名市集衝突——本 REQ 建議 plugins root 優先（CC 未明言）；採納？
   - OQ-2：FR-166-03／FR-166-14 之 fail-visible（不阻斷啟動）是否可接受，抑或 seed 明確配置時 fail-closed？
   - OQ-3：是否將 `CLAUDE_CODE_PLUGIN_CACHE_DIR`（plugins root 覆寫）一併納入本 REQ？目前列範圍外。
   - OQ-4：FR-166-10 零寫入是否僅以行為約定＋測試驗證（不做 fs 層防護）？
   - OQ-5：里程碑——M3、與 REQ-164 同批或其後？
3. 未裁決前不派工。

前序 REQ-165（SA-165 手單）等待同一批次裁決；兩者皆為 SA-164 OQ-2／OQ-4 授權之另立 REQ，Source=sa。

未動 backlog；未派工。
