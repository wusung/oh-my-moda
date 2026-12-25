# 功能描述
`/code-review` 在本機審查時必須支援 `REVIEW.md` 規則檔：先依儲存庫預設分支上的根目錄 `REVIEW.md` 執行；從 2.1.334 起，也必須沿著「已提交變更」的檔案路徑，讀取其上層資料夾中的 `REVIEW.md`。此需求讓團隊把審查規範版本化在 repo 中，而不必每次在 prompt 重打一次。

# Claude Code 行為（含來源）
- Claude Code 2.1.333（2026-11-30）：Added `REVIEW.md` support to `/code-review`：local reviews now follow the root `REVIEW.md` on your repository's default branch。
- Claude Code 2.1.334（2026-12-01）：Added folder-level `REVIEW.md` support to `/code-review`：local reviews also follow `REVIEW.md` files in folders above a committed change。
- Claude Code 2.1.335（2026-12-03）：Fixed `/code-review` with no target printing "REVIEW.md wasn't followed" in repos where only folders untouched by the committed changes have a `REVIEW.md`。
- Claude Code 2.1.337（2026-12-04）：Fixed `/code-review` skipping some `REVIEW.md` rules: past 150,000 bytes, in folders with brackets or parentheses in their name, and sometimes in every folder of a large repository。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得；僅採用上述可驗證條目，未文件化的合併順序不臆測）。

# 使用者故事
作為維護大型 repository 的工程師，我希望 `/code-review` 自動遵守根目錄與變更路徑上層資料夾中的 `REVIEW.md`，讓每個子系統都能定義自己的審查紅線與風格規則，而不必在每次審查時手動貼上規範。

# 功能需求 (FR)
- FR-110-01：執行本機 `/code-review` 時，系統必須讀取 repository 預設分支上的根目錄 `REVIEW.md`（若存在），並將其內容納入審查指示。
- FR-110-02：對已提交變更中的每個檔案，系統必須蒐集該檔案所在路徑向上至 repository root 的所有 `REVIEW.md`，並套用到該檔案的審查。
- FR-110-03：資料夾名稱包含 `[`、`]`、`(`、`)` 等字元時，`REVIEW.md` 仍必須被正確發現與套用，不得因路徑 glob/escape 問題被略過。
- FR-110-04：`REVIEW.md` 超過 150,000 bytes 時，系統不得靜默略過；必須明確回報略過原因，或以可預期方式截斷並標示，不得假裝已遵守。
- FR-110-05：在大型 repository 中，系統不得因規模因素而略過所有資料夾層級的 `REVIEW.md`；若因資源上限略過，必須逐項列出被略過的路徑與原因。
- FR-110-06：當 `REVIEW.md` 只存在於未被本次 committed changes 影響的資料夾時，`/code-review` 不得印出「REVIEW.md wasn't followed」這類誤導訊息；應回報這些規則不適用於本次變更。
- FR-110-07：`REVIEW.md` 的規則與內建審查提示衝突時，系統必須在輸出中標示採用的規則來源（root / folder；含路徑），不得無聲覆蓋。
- FR-110-08：`/code-review` 無明確 target 時，仍必須依同一規則解析 `REVIEW.md`；存在 `REVIEW.md` 但本次變更均不適用時，應明確回報「無適用規則檔」，而非報錯或沉默成功。倉庫完全沒有任何 `REVIEW.md` 時保持沉默，依 NFR-110-04（PM 裁決 2026-12-25，見變更紀錄）。

# 非功能需求
- NFR-110-01：`REVIEW.md` 探索不得引入網路存取；只讀取本機工作樹與預設分支可解析的內容。
- NFR-110-02：對單一 `REVIEW.md` 的讀取失敗（編碼、權限、超大檔）必須記錄可診斷訊息，且不得中止整個審查，除非使用者明確要求嚴格模式。
- NFR-110-03：應用規則的決策必須可從 debug log 重建：記錄發現的每個 `REVIEW.md`、其適用檔案範圍與是否套用。
- NFR-110-04：新增 `REVIEW.md` 支援不得改變未包含 `REVIEW.md` 的 repository 的既有 `/code-review` 行為。

# 驗收條件（可測試）
- AC-110-01：測試 repo 預設分支含根目錄 `REVIEW.md`（內容為「禁止新增 TODO」），變更引入 `TODO`；執行 `/code-review` 後， findings 指出違反該規則。
- AC-110-02：測試 repo 中 `pkg/a/REVIEW.md` 要求「函式需有 doc comment」；變更 `pkg/a/x.go` 觸發該規則，變更 `pkg/b/y.go` 不觸發該規則。
- AC-110-03：路徑含括號與方括號的資料夾（如 `pkg/(legacy)/[v1]/z.go`）內的 `REVIEW.md` 會被套用。
- AC-110-04：建立大於 150,000 bytes 的 `REVIEW.md` 時，輸出包含明確的大小超限／截斷提示，且不宣稱已完整遵守該規則。
- AC-110-05：本次變更未觸及任何含 `REVIEW.md` 的資料夾時，輸出不得出現「REVIEW.md wasn't followed」；應列出被視為不適用的規則檔或明確表示無適用規則。
- AC-110-06：debug log 中可看到每個被發現 `REVIEW.md` 的路徑、大小、適用檔案數與是否套用。

# 相依
- REQ-276-code-review-command（`/code-review` 本體：target 解析、findings 呈現與標籤；本需求只負責 `REVIEW.md` 規則檔解析並以 REQ-276 的 `REVIEW.md` 標籤呈現，不取代 REQ-060 cloud ultrareview）
- git 預設分支解析與 diff 檔案枚舉能力
- hooks/debug log 基礎能力（REQ-004-hooks、REQ-030-hooks）

# 建議里程碑
M2 — 程式碼審查品質能力；宜與 hooks/診斷輸出一起驗收。

# 開放問題
- 根目錄 `REVIEW.md`（預設分支）與資料夾 `REVIEW.md`（工作樹）衝突時的優先序為何未文件化；實作前需以 `/code-review` 實測或向上游確認。
- folder-level 規則是否套用到新增檔案的每一層上層目錄，或僅套用於變更檔案所在最近的 `REVIEW.md`；官方文案僅說 "folders above a committed change"。
- 150,000 bytes 上限是硬拒絕、截斷還是僅警告，官方未明載；oh-my-moda 應先採 fail-loud 並在輸出中標示。
- `REVIEW.md` 是否只在 `/code-review` 生效，或也影響其他 review 類命令（如 ultrareview）？目前來源僅涵蓋 `/code-review`。

# 變更紀錄
- 2026-12-20：相依段的「`/code-review` 本體（未實作）」改指向 REQ-276（SA-271 驗收 FAIL 釐清）。
- 2026-12-25：PM 裁決 FR-110-08 與 NFR-110-04 衝突（SA-119 check 23）：倉庫無任何 REVIEW.md 時保持沉默（NFR-110-04 優先）；FR-110-08「無適用規則檔」限於存在 REVIEW.md 但均不適用的情境。實作不需改，SA-119 判 PASS。
