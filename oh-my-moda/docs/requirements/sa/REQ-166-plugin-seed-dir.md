# 功能描述
為 ommd 新增 **plugin seed directory** 支援：`CLAUDE_CODE_PLUGIN_SEED_DIR` 環境變數指向一個或多個唯讀的預建外掛目錄（典型場景：容器映像／CI runner 在建置期預先 clone 市集與安裝外掛，執行期不取網路）。ommd 於啟動時從 seed 註冊市集、就地載入 seed 內的外掛快取，不 clone、不下載。

本 REQ 為 SA-164（OQ-4）之落地 REQ：PM 裁決「`CLAUDE_CODE_PLUGIN_SEED_DIR` 另立 REQ」。本 REQ 不改 REQ-164 任何語意；seed 市集受同一套 `strictKnownMarketplaces`／`blockedMarketplaces` 政策約束（PM 明示：政策照常適用）。

# Claude Code 行為（來源）
以下為 2026-12-05 自官方文件讀取之逐字／語意；來源：

- `https://code.claude.com/docs/en/plugins/org.md`（"Seed containers and CI"；2026-12-05 讀取）
- `https://code.claude.com/docs/en/env-vars.md`（`CLAUDE_CODE_PLUGIN_SEED_DIR`、`CLAUDE_CODE_PLUGIN_CACHE_DIR`；2026-12-05 讀取）
- `https://code.claude.com/docs/en/plugins/loading.md`（seed 之安裝跳過 refresh 條件；2026-12-05 讀取）
- `https://code.claude.com/docs/en/settings-reference.md`（project/local settings 不可設定之 env 變數清單含 `CLAUDE_CODE_PLUGIN_SEED_DIR`；2026-12-05 讀取）

逐字重點：

`CLAUDE_CODE_PLUGIN_SEED_DIR`（env-vars.md）：
- 「Path to one or more read-only plugin seed directories, separated by `:` on Unix or `;` on Windows. Use this to bundle a pre-populated plugins directory into a container image. Claude Code registers marketplaces from these directories at startup and uses pre-cached plugins without re-cloning.」

seed 工作流程（org.md "Seed containers and CI"）：
- 「For container images and CI runners that can't clone at runtime, pre-populate a plugins directory at build time and point `CLAUDE_CODE_PLUGIN_SEED_DIR` at it. Claude Code registers the seed's marketplaces at startup and loads plugin caches from the seed in place, without cloning.」
- 「A seed also serves users who have no git-host account.」
- 建置期：設 `CLAUDE_CODE_PLUGIN_CACHE_DIR=/opt/claude-seed` 後 `claude plugin marketplace add <src>`、`claude plugin install <name>@<marketplace>`，seed 即具備與 `~/.claude/plugins` 相同的版面：`known_marketplaces.json`、`marketplaces/<name>/`、`cache/<marketplace>/<plugin>/<version>/`。seed 可掛載於與建置時不同的路徑。
- 執行期：設 `CLAUDE_CODE_PLUGIN_SEED_DIR=/opt/claude-seed`；多個 seed 以 `:`（Unix）／`;`（Windows）分隔；「Claude Code uses the first seed that contains a given marketplace or plugin cache.」
- seed 內的外掛「aren't enabled on their own」：需在 managed settings 或專案 `.claude/settings.json` 的 `enabledPlugins` 啟用。
- 驗證：`claude -p --output-format stream-json --verbose`，init 事件之 `plugins` 列表中每個已載入外掛的 `path` 位於 seed 之下（如 `/opt/claude-seed/cache/your-marketplace/code-formatter/1.0.0`）。

seed 市集規則（org.md，逐條）：
- 「**Read-only**: Claude Code never writes to the seed and forces `autoUpdate` off for seed marketplaces.」
- 「**Build from the declared source**: if user or managed settings declare a seed marketplace's name in `extraKnownMarketplaces`, build the seed from that source and `ref`.」
- 「**Opting out**: when the repository's settings enable a seed plugin, users opt out with `claude plugin disable`, not by removing the marketplace.」
- 「**Update and remove fail**: `claude plugin marketplace update <name>` and `remove` without `--scope` on a seed marketplace fail with a message that names the seed directory.」
- 「**Policy still applies**: the allowlist and blocklist check a seed marketplace's recorded source too. Allow the source you built the seed from.」
- 無對外 git 存取的機隊：seed ＋ shared mount 上的 `directory`／`file` 市集來源；搭配 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`。

loading.md（安裝流程）：
- `claude plugin install name@marketplace` 之安裝前 refresh 跳過條件含「A seed directory supplies the marketplace」。
- 「In a seed directory: you have nothing to run」——seed 提供的外掛不需安裝即可載入。

settings-reference.md：
- `CLAUDE_CODE_PLUGIN_SEED_DIR` 屬「Variables that change how Claude Code starts or syncs」，project／local settings 的 `env` 區塊**不可**設定（被忽略並於 debug log 警告）；可由 process env、user settings 或 managed settings 的 `env` 提供。

# ommd 現況（2026-12-05 實測）
- `rg -i 'SEED_DIR|PLUGIN_CACHE_DIR|known_marketplaces|plugins/cache' crates/` → 零命中（2026-12-05 實測）。
- ommd 無 plugin install／marketplace 實作（REQ-164 現況章節：`/plugin` 命令面未實作；`--plugin-dir`／`--plugin-url`（REQ-044/045）未實作）；無 plugins root 目錄管理（`~/.claude/plugins` 等價物）。
- 前置 REQ：REQ-164（市集政策；seed 市集適用同一 allowlist／blocklist）、REQ-063（`/plugin` 命令面）、REQ-044/045（sideload 旗標）。本 REQ 為純新增的啟動期載入路徑，不改變任何現有語意。

# 使用者故事
作為平台工程師，我希望在容器映像建置期預備外掛 seed，執行期（CI、受限網路、無 git 帳號開發機）ommd 直接從 seed 載入市集與外掛，不依賴網路與執行期 clone；作為安全管理員，我希望 seed 市集同樣受 managed `strictKnownMarketplaces`／`blockedMarketplaces` 約束，且 seed 不可被執行期寫入、autoUpdate 強制關閉；作為開發者，我希望 `enabledPlugins` 照常決定哪些 seed 外掛被啟用，且 `--debug` 能看出每個外掛實際從哪個 seed 載入。

# 功能需求 (FR)

## A. 解析與優先序
- FR-166-01：ommd 啟動時讀取 `CLAUDE_CODE_PLUGIN_SEED_DIR`（process env、user settings `env`、managed settings `env`；project／local settings 的同名變數忽略並於 `--debug` 記錄警告）。以平台分隔符切割（Unix `:`／Windows `;`），去除空項；空字串或未設 → 無 seed（現況行為）。
- FR-166-02：多個 seed 依序排列；同一市集或外掛快取由**第一個**含有之 seed 提供（first-match wins）；路徑可掛載於與建置期不同的位置（全部路徑於載入時解析為現值）。
- FR-166-03：單一 seed 目錄不存在或不可讀 → 該 seed 跳過、`--debug`／stderr 記錄警告（含路徑），不影響其餘 seed、不中止啟動（fail-visible，不 fail-closed；理由：seed 為加速用途，誤設不應阻斷 session）。整體政策判斷失敗（FR-166-08）仍依 REQ-164 fail-closed。

## B. 載入語意
- FR-166-04：seed 版面與 plugins root 相同：根目錄含 `known_marketplaces.json`、`marketplaces/<name>/`、`cache/<marketplace>/<plugin>/<version>/`。啟動時註冊 seed 內市集（記錄於記憶體，不寫回任何 settings 檔），外掛 cache 就地載入，不 clone、不下載、不 refresh。
- FR-166-05：seed 市集之 autoUpdate 強制關閉（無論任何 scope 之 `autoUpdate` 設定）；`DISABLE_AUTOUPDATER`／`DISABLE_UPDATES`／`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 語意不變。
- FR-166-06：seed 內外掛不自動啟用；須由 managed settings 或專案 `.claude/settings.json` 之 `enabledPlugins` 啟用（託管規則優先於使用者規則，依 REQ-164 enabledPlugins 受管鎖定語意）；seed 僅提供**載入來源**，不改變**啟用語意**。
- FR-166-07：`${CLAUDE_PLUGIN_ROOT}` 指向 seed 內 cache 路徑（如 `<seed>/cache/<marketplace>/<plugin>/<version>/`）；`${CLAUDE_PLUGIN_DATA}` 指向使用者可寫的 data 目錄（seed 唯讀，data 不得寫入 seed）。
- FR-166-08：**seed 市集受 managed 政策約束**：`strictKnownMarketplaces`／`blockedMarketplaces` 依 seed 市集於 `known_marketplaces.json` 記錄之來源（source）比對——先 blocklist 後 allowlist（與 REQ-164 順序一致）；不符者不載入，`/plugin`（或等效介面）顯示 `Marketplace "<name>" is not in the allowed marketplace list` 或 `Marketplace "<name>" is blocked by enterprise policy`；無 allowlist 時照常載入。這是「政策照常適用」的落點。
- FR-166-09：seed 市集之 `claude plugin marketplace update <name>` 與不帶 `--scope` 的 `remove` 失敗，錯誤訊息須指名 seed 目錄路徑；install 流程對 seed 提供之市集跳過安裝前 refresh（對齊 CC loading.md 跳過條件）。

## C. 唯讀與隔離
- FR-166-10：ommd 對 seed 目錄**零寫入**：不建立／更新／刪除 seed 內任何檔案；不寫入 `known_marketplaces.json`；SBOM／資料目錄（`data/`）不得位於 seed 內。啟動前後 seed 目錄之檔案集合與 mtime 應不變（AC 驗證）。
- FR-166-11：seed 與使用者 plugins root（預設 `~/.claude/plugins`；`CLAUDE_CODE_PLUGIN_CACHE_DIR` 覆寫——見 OQ-3）並存時，同名市集以**使用者 root 優先或 seed 優先**？→ 依 CC「first seed wins」僅適用 seed 之間；seed 與 plugins root 之間，**plugins root 優先**（已安裝者不被 seed 覆蓋），理由：避免升級路徑被陳舊 seed 遮蔽；此為 ommd 明示語意（OQ-2 交 PM 確認）。

## D. 可觀測性與錯誤訊息
- FR-166-12：`--debug` 輸出：每個 seed 路徑、註冊的市集名、被擋下的市集（政策）、每個外掛的實際載入路徑（須含 seed 路徑前綴可辨識）；`--debug` 之 init 事件（若有 `-p` 輸出）之 `plugins[].path` 位於 seed 下。
- FR-166-13：所有 seed 相關錯誤訊息含 seed 目錄路徑與市集名（NFR 對齊 REQ-118 之來源識別慣例）。
- FR-166-14：seed 內 `marketplace.json`／`plugin.json` 解析失敗 → 該市集／外掛跳過、記錄錯誤、不影響其他市集／外掛；整體 fail-open（seed 是加速層，不是信任邊界；信任邊界是 FR-166-08 的政策檢查）。

## E. 環境變數邊界
- FR-166-15：`CLAUDE_CODE_PLUGIN_SEED_DIR` 僅自 process env、user settings `env`、managed settings `env` 讀取；project／local settings `env` 內之同名變數忽略並記錄警告（對齊 settings-reference「project/local can't set」清單）。
- FR-166-16：seed 機制不提供任何旗標停用單次執行（`--no-seed` 之類）；停用方式＝環境變數設空字串（對齊 CC env 語意「set to `""` to unset」）。

# 非功能需求
- NFR-166-01：seed 路徑檢查與市集註冊不增加啟動時間逾 100 ms／seed（基準：10 市集、100 外掛快取）。
- NFR-166-02：對 seed 目錄的所有存取皆為唯讀；測試以唯讀掛載（`chmod -w` 或 read-only mount）驗證 session 全程可用且無寫入嘗試（含 update/autoUpdate/refresh 路徑）。
- NFR-166-03：seed 路徑字串不得解譯為 shell 片段；以 `Command` 直接 exec，無 shell 介入。
- NFR-166-04：錯誤訊息不洩漏 seed 以外的路徑結構；錯誤中僅出現相關 seed 路徑與市集名。
- NFR-166-05：seed 與 `enabledPlugins`／政策判定不增加權限面：seed 不降低任何既有 deny 規則之效力。

# 驗收條件（可測試）
- AC-166-01：建一測試 seed（`known_marketplaces.json`＋`marketplaces/test-mp/`＋`cache/test-mp/hello/1.0.0/`），`CLAUDE_CODE_PLUGIN_SEED_DIR=<seed>` 啟動、`enabledPlugins` 啟用 `hello@test-mp` → 外掛載入，`--debug` 顯示載入路徑位於 seed 下；離線（無網路）可完成。
- AC-166-02：seed 市集未於任何 `enabledPlugins` 出現 → 外掛不載入（seed 不自動啟用）。
- AC-166-03：managed `strictKnownMarketplaces: [{source: git, url 指向 evil}]` 而 seed 市集來源為官方 → 不在允許清單 → 不載入，訊息含市集名與政策原因（FR-166-08）。
- AC-166-04：`blockedMarketplaces` 命中 seed 市集來源 → 不載入（blocklist 優先於 allowlist）。
- AC-166-05：`claude plugin marketplace update test-mp`（或等效 ommd 子命令）→ 失敗，錯誤訊息含 seed 目錄路徑；`remove` 不帶 `--scope` 同。
- AC-166-06：兩個 seed 皆含同名市集 → 使用第一個 seed 的市集（first-match wins）；第一個 seed 缺該外掛時不回落到第二個（市集級別 first-match）。
- AC-166-07：`CLAUDE_CODE_PLUGIN_SEED_DIR="/nonexistent"` → 啟動成功、stderr／`--debug` 有警告含該路徑、其他功能不受影響。
- AC-166-08：seed 目錄唯讀（chmod 555）跑完整 session（啟動、plugin list、`--debug`）→ 無寫入嘗試（可用 audit/strace 或掛載驗證）。
- AC-166-09：project `.claude/settings.json` 的 `env.CLAUDE_CODE_PLUGIN_SEED_DIR=/evil` → 被忽略，`--debug` 有警告；session 不載入 /evil。
- AC-166-10：seed 內 `plugin.json` 損毀 → 該外掛跳過、錯誤記錄含路徑、其餘市集正常。
- AC-166-11：managed settings `enabledPlugins: {"hello@test-mp": false}` → seed 外掛不載入（受管 false 封鎖所有 scope）。
- AC-166-12：`CLAUDE_CODE_PLUGIN_SEED_DIR=""` → 視為未設，現況行為。

# 依賴
- REQ-164-managed-marketplace-policy（seed 市集政策檢查沿用其 allowlist／blocklist 實作；FR-166-08／FR-166-09 直接依賴）
- REQ-063（`/plugin` 命令面；seed 相關子命令失敗訊息）、REQ-044／REQ-045（sideload 旗標；互不隸屬，列於交叉引用）
- REQ-005（如 seed 需與 transport／headless 路徑整合）
- crates/oh-my-moda-agent（`plugin.rs`、`slash_commands.rs`）、crates/oh-my-moda-cli（啟動與 env 讀取）

# 相關但不在本 REQ 範圍
- `CLAUDE_CODE_PLUGIN_CACHE_DIR`（plugins root 覆寫）：CC 建置 seed 時使用；本 REQ 僅涵蓋執行期讀取路徑。是否支援列 OQ-3。
- `CLAUDE_CODE_SYNC_PLUGIN_INSTALL=1`、`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`、`DISABLE_AUTOUPDATER`：語意不變，僅交叉引用。
- claude.ai 同步外掛（`synced/`）：ommd 無 claude.ai 整合，不適用。
- seed 的「建置工具鏈」（以何命令產生 seed）屬部署文件，非本 REQ；本 REQ 只定義 ommd 消費 seed 的語意。
- Desktop／IDE 分發：不適用。

# 開放問題（待 PM 裁決）
- OQ-1（PM 裁決）：seed 與 plugins root 同名市集衝突時的優先序——本 REQ 建議 plugins root 優先（FR-166-11）；是否採納？（CC 未明言跨來源優先序，僅 seed 之間 first-match。）
- OQ-2（PM 裁決）：fail-open（FR-166-03／FR-166-14）是否可接受？抑或 seed 明確配置時應 fail-closed？
- OQ-3（PM 裁決）：是否一併納入 `CLAUDE_CODE_PLUGIN_CACHE_DIR`（plugins root 覆寫）？納入可完備「seed 建置→執行」鏈，但擴大面。
- OQ-4（PM 裁決）：seed 目錄的唯讀強制（FR-166-10）是否僅以行為約定＋測試驗證（不做 fs 層防護）？
- OQ-5（PM 裁決）：里程碑——建議 M3，與 REQ-164 同批或其後（依賴 REQ-164 的政策實作）。

# 里程碑（建議，待 PM 裁決）
M3。前置：REQ-164 落地（seed 市集政策檢查依賴）；無其他硬前置。

# 裁決紀錄
（待 PM 裁決；前置背景：SA-164 OQ-4 裁決「`CLAUDE_CODE_PLUGIN_SEED_DIR` 另立 REQ，由 SA 於下一批 SA 巡檢批次提出」——本 REQ 即該另立項，2026-12-05 提出，SA 巡檢批次產出。）
