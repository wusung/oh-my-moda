# 功能說明
`claude doctor` 子命令用於診斷 Claude Code 安裝狀態，檢查設定檔、API 連線、遠端控制、自動更新等健康狀態，並輸出診斷報告。

# Claude Code 行為（來源）
基於 `claude doctor --help` 與實際執行輸出：
- `claude doctor`：檢查安裝健康狀態，不需信任提示即可讀取當前目錄的設定檔。{: .claude-help}
- 輸出範圍：版本、提交 hash、平台、路徑、設定安裝方式、搜尋功能、自動更新狀態、API 連線、遠端控制、組織政策、訂閱驗證、功能旗標、Remote Control 可用性。
- 環境變數 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 會禁用非必要流量（如自動更新、API 連線測試）。

# 使用者故事
作為開發者，我希望在遇到 Claude Code 異常時能快速診斷安裝狀態，以便排除設定錯誤或環境問題。

# 功能需求 (FR)
- FR-065-01：系統必須接受 `claude doctor` 命令，輸出安裝健康狀態報告。
- FR-065-02：報告必須包含版本、提交 hash、平台、安裝路徑、設定安裝方式。
- FR-065-03：報告必須檢查搜尋功能、自動更新狀態、API 連線可用性。
- FR-065-04：報告必須檢查遠端控制狀態（連線、訂閱驗證、功能旗標、Remote Control 可用性）。
- FR-065-05：報告必須檢查組織政策與訂閱驗證狀態。
- FR-065-06：環境變數 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 必須被尊重，禁用非必要流量測試。

# 非功能需求 (NFR)
- NFR-065-01：診斷報告生成時間不得超過 5 秒。
- NFR-065-02：報告輸出格式必須一致，易於解析與閱讀。

# 輸出範例與格式規則（對標 Claude Code 2.1.353）
來源：本機 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 claude doctor </dev/null`（2026-12-20 sa 實跑，`cat -A` 核對字元；與 PM 提供的輸出一致，僅 This machine 一行因信任狀態不同）。

## Claude Code 原版輸出（參考）
```
Claude Code doctor

Running: native (2.1.353)
Commit: c527e08953da
Platform: linux-x64
Path: /home/ubuntu/.local/share/claude/versions/2.1.353
Config install method: native
Search: OK (bundled)
Auto-updates: disabled (set by env: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC)
Auto-update channel: latest
Last update attempt: failed (install_failed) — 2026-12-19
Managed settings (remote): not fetched — no usable credentials for the settings fetch
Organization policy: not fetched: no API key or claude.ai sign-in for the policy lookup (apiKeyHelper keys are not used for it)

API connectivity
- Not tested: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC is set

Remote Control
Remote Control requires a claude.ai subscription. Run claude auth login to sign in with your claude.ai account.
- Not signed in to claude.ai
- claude.ai subscription auth not active
- Sign-in is missing the user:profile scope
- Organization not found
- Feature-flag evaluation disabled (disabled by CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC)
- Remote Control availability could not be verified (no server response this session)

This machine
- Shell start, without startup files: 18 ms (fastest of 3 runs of /bin/bash --version)

No installation issues found.

For a full setup checkup that can also fix issues, run /doctor in a Claude Code session on this machine.
```

註：qa 回報 CC 用樹狀 `└`，與 2.1.353 `claude doctor` 實際輸出不符；實測全文沒有 `└`／`├`，條列一律用行首 `- `。以本節為準。

## ommd 預期輸出（格式範例；值為示意）
```
ommd doctor

Running: <安裝方式> (<版本>)
Commit: <12 碼 hash>
Platform: linux-x64
Path: <執行檔所在目錄>
Config install method: <安裝方式>
Search: OK (bundled)
Auto-updates: disabled (set by env: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC)
Auto-update channel: latest
Last update attempt: <never | ok — YYYY-MM-DD | failed (<代碼>) — YYYY-MM-DD>
Managed settings (remote): not fetched — <原因>
Organization policy: not fetched: <原因>

API connectivity
- Not tested: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC is set

Remote Control
<一句說明前提的句子，以句號結尾。>
- <逐項狀態>

This machine
- Shell start, without startup files: <N> ms (fastest of 3 runs of <shell> --version)

No installation issues found.

For a full setup checkup that can also fix issues, run /doctor in an ommd session on this machine.
```

## 格式規則（AC-065-04 逐條驗證）
| 項目 | 規則 |
|---|---|
| 標題 | 第 1 行 `<程式名> doctor`（ommd 為 `ommd doctor`），無底線（不得有 `===`／`---`），第 2 行空白 |
| 基本資訊區 | 每行 `Key: value`，行首不縮排；冒號後恰一個空白；Key 為句首大寫（sentence case），順序同上 |
| 補充說明 | 括號 ` (說明)` 接在值後、前有一空白；補充原因用前後各一空白的 em dash ` — `（U+2014），不用 `-`／`--` |
| 段落 | 段與段之間恰一行空白；段標題獨佔一行、不縮排、無冒號、無底線（`API connectivity`、`Remote Control`、`This machine`） |
| 條列 | 段內每項以行首 `- `（hyphen＋一空白）開頭，**不縮排**；不得用 `└`／`├`／`•`／兩空白縮排 |
| 段說明句 | 段標題後可有一行不帶 `- ` 的完整句子（句號結尾），只用於說明前提（如 Remote Control） |
| 狀態值（布林） | 不用 `yes`／`no`／`true`／`false`；以狀態詞表示：`OK`、`enabled`、`disabled`、`not fetched`、`failed (<代碼>)`、`Not tested: <原因>`；由環境變數造成的停用標 `(set by env: <變數名>)` 或 `(disabled by <變數名>)` |
| 數值 | 數字與單位間一空白（`18 ms`） |
| 結尾 | 空白行後一行總結：無問題時 `No installation issues found.`；再空白行後一行提示句；兩者以句號結尾 |
| 標點 | 一律半形 ASCII 標點（em dash 除外）；`Key: value` 行尾不加句號；行尾無多餘空白 |

# 驗收條件（可測試）
- AC-065-01：執行 `ommd doctor` 時，系統應輸出版本、提交 hash、平台、安裝路徑等基本資訊，且無錯誤。
- AC-065-02：執行 `ommd doctor` 時，系統應檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態。
- AC-065-03：執行 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` 時，報告應顯示「Auto-updates: disabled」且不測試 API 連線。
- AC-065-04：報告輸出格式必須與「輸出範例與格式規則」一節一致，逐條驗證格式規則表（標題、基本資訊區、段落、條列 `- ` 不縮排、無 `└`／`├`、狀態值不用 yes/no/true/false、em dash、結尾總結句）；值不比對。

# 變更紀錄
- 2026-12-20：依 PM 要求補「輸出範例與格式規則」：附 CC 2.1.353 `claude doctor` 實際輸出（sa 本機實跑核對）、ommd 預期輸出範例與縮排／標點／狀態值規則表；AC-065-04 改為對照該節逐條驗證。更正 qa「CC 用樹狀 └」：2.1.353 實測無 └，條列為行首 `- `。
