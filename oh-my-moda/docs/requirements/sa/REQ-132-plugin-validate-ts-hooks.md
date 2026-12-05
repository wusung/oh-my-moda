# 功能說明
Claude Code 2.1.323 起，`claude plugin validate` 會對外掛的 TypeScript hooks 模組執行型別檢查；每項檢查結果（finding）以 warning 呈現，傳入 `--strict` 時任何 finding 都會使驗證失敗。本 REQ 規範 ommd 對應的行為。

# Claude Code 行為（來源）
Claude Code 2.1.323（2026-11-12）changelog，Added 節，逐字原文：

> Added type checking of a plugin’s TypeScript hooks module to
> `claude plugin validate`
> ; each finding is a warning, and
> `--strict`
> fails on it

【來源: https://code.claude.com/docs/en/changelog（2.1.323, 2026-11-12）】

補充脈絡（不改寫來源語意）：
- 來源說明每個 finding 是 warning，且 `--strict` 會使其失敗；未說明 finding 的輸出格式、`--strict` 是否同時提升其他既有 warning、hooks 模組的定位規則與工具鏈來源；這些列為開放問題，不自行發明。
- 本 REQ 僅涵蓋 TypeScript hooks 模組的型別檢查；同版本另一條 changelog（`claude plugin validate` 新增 mod's `engine.create` hook 的 `$` nouns 檢查）屬 mods／Code Mode 範疇，另案處理，不在本 REQ 範圍。
- `engines["claude-code"]` 版本閘控見 REQ-131-plugin-engines-version-gate.md。

# 使用者故事
作為外掛作者，我希望在 `ommd plugin validate` 時提早發現 TypeScript hooks 模組的型別錯誤——平常作為 warning 提醒，在 CI 中以 `--strict` 嚴格把關——而不必等到工作階段執行 hook 才炸開。

# 功能需求 (FR)
- FR-132-01：當外掛含有 TypeScript 形式的 hooks 模組時，`ommd plugin validate <path>` 必須對該模組執行型別檢查。
- FR-132-02：每個型別檢查 finding 必須以 warning 呈現（位置、訊息清楚可讀）；未傳 `--strict` 時，finding 不影響 validate 的退出碼（成敗仍由既有 validate 規則決定）。
- FR-132-03：傳入 `--strict` 時，任一型別檢查 finding 必須使 validate 以非零退出碼結束。
- FR-132-04：型別檢查無法執行（工具鏈不可用、模組解析失敗、設定錯誤）時，必須輸出可診斷的原因；不得靜默略過或偽造「通過」。是否視為 finding 或硬性錯誤，依開放問題決議後定案。
- FR-132-05：外掛無 TypeScript hooks 模組（含純 JS hooks 或無 hooks）時，validate 行為與引入本功能前一致，不新增輸出。
- FR-132-06：型別檢查僅為靜態檢查：不得執行 hooks、不得修改外掛檔案、不得寫入外掛目錄。

# 非功能需求
- NFR-132-01：finding 輸出必須包含檔案路徑與行號（若可取得），格式與既有 validate 的錯誤輸出一致。
- NFR-132-02：型別檢查不得拖慢其他 validate 項目（manifest、目錄結構等）的回報；失敗或逾時不得使其他檢查項中止。
- NFR-132-03：ommd 退出碼契約穩定：0＝無 finding 或無 --strict 且既有規則通過；非零＝失敗（既有規則失敗，或 --strict 下有 finding）。

# 驗收條件（可測試）
- AC-132-01：fixture 外掛的 TS hooks 模組含一個型別錯誤：`ommd plugin validate <path>` 輸出該錯誤位置並以 warning 呈現；無 `--strict` 時退出碼為 0（假設既有規則全過）。
- AC-132-02：同一 fixture 加上 `--strict`：退出碼非零，輸出指出 finding。
- AC-132-03：型別正確的 TS hooks 外掛：`validate` 與 `validate --strict` 皆無新增 finding，退出碼與現行行為一致。
- AC-132-04：無 hooks／純 JS hooks 外掛：輸出與現行行為一致（無型別檢查相關輸出）。
- AC-132-05：每則 finding 至少包含檔案路徑與行號（或可定位的位置資訊）。
- AC-132-06：型別檢查期間工作階段外的檔案不被寫入；外掛目錄內容在驗證前後一致（fixture 比對 hash）。

# 開放問題（待確認，不自行決定）
- hooks 模組的定位規則：由 plugin.json 的 hooks 欄位指向 `.ts`？約定路徑？還是掃描目錄？
- 型別檢查的工具鏈來源：ommd 內建 TypeScript 編譯器、要求外掛 devDependencies、或呼叫外部 `tsc`？版本如何鎖定？是否需要外掛自帶 tsconfig？
- 外掛依賴（node_modules）缺失時的行為：型別檢查降級為 warning 並註明略過？或直接失敗？
- `--strict` 的提升範圍：只提升型別檢查 finding，還是同時提升既有的其他 warning（manifest 欄位、schema 提醒等）？
- finding 的輸出格式是否隨 `validate --json`（若有）輸出；人讀格式是否與既有錯誤列表同一種格式？
- 純 JavaScript hooks 是否啟用 checkJs？型別宣告檔（.d.ts）是否也納入？
- 型別檢查逾時預算為何？是否需要旗標可調？
- `engines["claude-code"]` 閘控（REQ-131）與 validate 的順序：先過 engines 檢查再型別檢查，還是相反？

# 相依
- REQ-063-plugin-command.md（`plugin validate` 主體；FR-063-06／AC-063-03 的延伸）
- REQ-131-plugin-engines-version-gate.md（同批 plugin 管理面；見開放問題中的先後順序）
- REQ-044-plugin-dir.md、REQ-045-plugin-url.md（驗證對象的載入路徑共用）
- REQ-114-code-mode.md（mods／`engine.create`／`$` nouns 屬同版本另一條 changelog，另案處理）

# 建議里程碑
M2 — 隨 plugin 管理面（REQ-063／REQ-131）同批實作，使外掛在安裝前即可攔下 TS 型別錯誤。
