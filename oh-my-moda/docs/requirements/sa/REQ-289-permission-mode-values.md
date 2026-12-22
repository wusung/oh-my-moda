# REQ-289：`--permission-mode` 與 `permissions.defaultMode` 接受 Claude Code 的值

**狀態：** 已採用（PM 2026-12-20，968c693c5；backlog SA-307；OQ-1～4 已裁決，OQ-5 交 Lead）。FR-289-03、AC-289-04 於 2026-12-22 抽出，由 D-117（High）實作，SA-307 不含這兩條；OQ-3 已改判

## 功能描述
讓 ommd 的權限模式在 CLI（`--permission-mode`）與設定檔（`permissions.defaultMode`）都接受 Claude Code 的值，大小寫與 CC 相同。ommd 現有舊值依 OQ-1 保留為別名並印 deprecation。並核對 ommd `auto` 與 CC `auto` 的語意（同名但語意不同）。

### 與 REQ-153 的分工
- REQ-153 定義各模式「放行／提示／拒絕」的矩陣語意。
- 本 REQ 只定義值域、別名、設定鍵、設定來源範圍，以及 `auto` 的語意核對。
- REQ-153 缺以下內容，所以不足以單獨作為 SA-307 的規格：
  - 接受哪些字串、大小寫；
  - `default` 與 `manual` 的關係；
  - `accept` 舊值怎麼處理；
  - 設定鍵 `mode` 與 `defaultMode` 的差異；
  - project 設定能不能設 `bypassPermissions`。
- REQ-153 FR-153-21 的對照表已被 REQ-043 取代，表中 `auto ~ CC 不逐次提示` 的寫法也與本 REQ 實測不符。

## 現況（ommd，main）
- CLI：`crates/oh-my-moda-cli/src/args.rs:332` `parse_permission_mode` 只接受 `manual`／`plan`／`accept`／`auto`，不分大小寫。
- 設定：
  - `crates/oh-my-moda-config/src/settings.rs:341` 鍵名是 `permissions.mode`，不是 CC 的 `permissions.defaultMode`。
  - enum `PermissionMode`（`settings.rs:436`）沒有 serde 改名，只接受 PascalCase（`Manual`、`BypassPermissions`…），由 D-058 修正中。
- 語意：`crates/oh-my-moda-config/src/permission.rs:395-419`，沒命中規則時：

  | 模式 | ommd 現況 |
  |---|---|
  | Manual | 唯讀放行，其餘提示 |
  | Accept／AcceptEdits | 唯讀、檔案編輯、cwd 內 fs 指令放行，其餘提示 |
  | Plan | 唯讀放行，其餘提示 |
  | **Auto** | **一律放行** |
  | DontAsk | 拒絕 |
  | BypassPermissions | 放行 |

- `-p` 路徑不套用 `--permission-mode`（D-057，修正中）。

## Claude Code 行為（CC 2.1.353 黑箱實測，2026-12-20，SA）

**環境**
- 本機假 Messages API，隔離 `CLAUDE_CONFIG_DIR`，假金鑰。
- 指令基底：`claude -p go --output-format stream-json --verbose …`。
- 模式以 stream-json `system/init` 的 `permissionMode` 欄位判讀。
- 證據：`/tmp/cc307/out/`，暫存、未進 repo。

### A. CLI `--permission-mode`

| 值 | 結果 |
|---|---|
| `default` | 接受，init `permissionMode: "default"`（`--help` 沒列，但可用） |
| `manual` | 接受，init 為 `"default"`（`manual` 是 `default` 的顯示名） |
| `acceptEdits`／`plan`／`auto`／`dontAsk`／`bypassPermissions` | 接受，init 為同名值 |
| `accept`、`Manual`、`acceptedits`、`ACCEPTEDITS`、`bogus` | exit 1：`error: option '--permission-mode <mode>' argument '<v>' is invalid. Allowed choices are acceptEdits, auto, bypassPermissions, manual, dontAsk, plan.`（**大小寫敏感**） |

### B. 設定 `permissions.defaultMode`（專案 `.claude/settings.json`）

| 值 | init | `claude doctor` |
|---|---|---|
| `default`、`acceptEdits`、`dontAsk` | 同名值 | 無警告 |
| `manual` | `default` | 無警告（接受） |
| `Manual`、`accept`、`bogus` | `default`（無效值退回 default） | `Invalid settings` 列出：`permissions.defaultMode: Invalid value. Expected one of: "acceptEdits", "auto", "bypassPermissions", "default", "dontAsk", "plan"`，附 `Suggested fix: Valid modes: …` |
| `BypassPermissions`（PascalCase） | `default` | 同上（無效） |
| `auto`、`bypassPermissions` | **`default`**（專案設定不能設這兩個值） | 無警告 |
| 鍵寫成 `permissions.mode: "bypassPermissions"`（ommd 鍵名） | `default`（CC 不認這個鍵） | — |

### C. 設定來源範圍

| 來源 | `auto` | `bypassPermissions` | `plan` |
|---|---|---|---|
| user（`$CLAUDE_CONFIG_DIR/settings.json`） | 生效 | 生效 | 生效 |
| project（`.claude/settings.json`） | 不生效 → `default` | 不生效 → `default` | — |
| local（`.claude/settings.local.json`） | — | 不生效 → `default` | — |

CLI 與設定同時給時，CLI 優先：設定 `acceptEdits` 加 `--permission-mode plan`，結果為 `plan`。

### D. 各模式行為
模型依序呼叫以下工具：
1. Read cwd 外的檔案；
2. Bash `ls <cwd>`；
3. Bash `touch <cwd>/probe.txt`；
4. Write `<cwd>/w.txt`。

| 模式 | Read（cwd 外） | ls | touch（cwd 內） | Write（cwd 內） |
|---|---|---|---|---|
| default | 拒（haven't granted） | 放 | 拒（needs approval） | 拒 |
| acceptEdits | 拒 | 放 | 放 | 放 |
| auto | 放 | 放 | 放 | 放 |
| bypassPermissions | 放 | 放 | 放 | 放 |
| bypassPermissions ＋ deny `Bash(touch *)`、`Write` | 放 | 放 | **拒**（`Permission to use Bash with command touch … has been denied.`） | **拒**（bare deny 使 Write 從工具清單移除：`No such tool available: Write`） |

**CC `auto` 需要分類器時**（同日 D-059 實測 `/tmp/cc059/out/m-auto`）：
- cwd 外的寫入（`echo > /tmp/cc059/out/ran.txt`）被拒，tool_result 為：`Auto mode is unavailable: its safety check does not run for this session, so Bash was not run. Other actions that need the check will be denied too, and retrying won't help. Finish what you can without them, then tell the user what is blocked and that they can switch to another permission mode.`
- 假 API 沒有收到任何分類器請求：本環境（自訂 `ANTHROPIC_BASE_URL`）沒有分類器，CC 直接拒絕，不放行。
- `-p` 結果 `is_error: true`，exit 1。
- 以 `--permission-mode plan` 啟動也走同一條（plan 期間的 shell 指令交給 auto 分類器，D-059 m-plan）。

### E. ommd `auto` 與 CC `auto` 核對結論
- CC `auto`：
  - 低風險動作直接放行（讀取、cwd 內編輯與 fs 指令，D 表）。
  - 其餘交給分類器；**分類器無法執行時一律拒絕（fail-closed）**，並告訴模型改用其他模式。
- ommd `auto`（`permission.rs:415`）：沒命中規則的呼叫一律放行，沒有分類器，等於 CC `bypassPermissions`（deny 規則仍生效）。
- 兩者同名，但在「需要審查的動作」上**結果相反**（CC 拒、ommd 放）。
- moda 端點沒有 CC 的分類器服務，所以 ommd 在 moda 上對標 CC 的正確行為就是 CC「分類器無法執行」那條路徑。

## 使用者故事
- 作為從 Claude Code 搬設定過來的使用者，我把 `"defaultMode": "acceptEdits"` 或 `--permission-mode bypassPermissions` 原封不動用在 ommd，應該得到相同模式。
- 作為 CI 維護者，我在 `--permission-prompts auto` 別名移除前，需要 `--permission-mode bypassPermissions` 這條替代路徑（REQ-043 OQ-1 裁決）。

## 功能需求（FR）
- **FR-289-01 CLI 值域**
  - `--permission-mode` 接受 `default`、`manual`、`acceptEdits`、`plan`、`auto`、`dontAsk`、`bypassPermissions`，大小寫敏感。
  - `manual` 與 `default` 為同一模式，內部與輸出（`-p` stream-json init 的 `permissionMode`、hook 輸入的 `permission_mode`）一律寫 `default`。
  - 其他值是 CLI 錯誤，exit 1，訊息列出允許值（對標 A 表）。
  - ommd 舊值 `accept` 依 OQ-1 處理。
- **FR-289-02 設定鍵與值**
  - 設定鍵為 `permissions.defaultMode`。
  - 值接受 `default`、`acceptEdits`、`plan`、`auto`、`dontAsk`、`bypassPermissions`，另接受 `manual`（等同 `default`、不警告），大小寫敏感。
  - 無效值：該鍵退回 `default`，`ommd doctor` 的 Invalid settings 列出檔案、`permissions.defaultMode` 與允許值清單（對標 B 表文字），其餘設定照常載入。
  - ommd 舊鍵 `permissions.mode` 與 PascalCase 值依 OQ-2 處理。
- **FR-289-03 設定來源範圍**（由 D-117 實作；完整規則見 REQ-293 FR-293-13，兩者不一致時以 REQ-293 為準）
  - project 與 local 設定的 `defaultMode: "auto"`／`"bypassPermissions"` 不生效，資料夾已受信任也一樣。
  - 忽略後改用較低優先層的值，都沒有才是 `default`。
  - user 設定與 CLI 旗標可以設這兩個值。
  - 忽略時在 stderr 印一行警告；`-p` 的 stdout 不得混入。
- **FR-289-04 優先序**：CLI 旗標 > 設定 `defaultMode` > `default`。`-p` 與互動模式一致（依賴 D-057）。
- **FR-289-05 `auto` 語意（對標 CC 無分類器路徑）**
  - ommd 沒有分類器。`auto` 模式中：
    - 讀取類與 acceptEdits 會放行的動作直接放行；
    - 其餘需要審查的動作一律拒絕，tool_result 對標 E 段 CC 文字（說明安全檢查無法執行、改用其他模式）。
  - deny／ask 規則照 REQ-153 優先。
  - 此項**改變 ommd 現行 `auto` 行為（一律放行 → 審查類拒絕）**，見 OQ-4。
- **FR-289-06 `bypassPermissions`**
  - 沒命中規則的呼叫全部放行，deny 規則仍生效（對標 D 表）。
  - bare 工具名 deny（如 `Write`）使該工具不提供給模型，與 REQ-153 FR-153-08 一致。
- **FR-289-07 文件**
  - `ommd --help` 的 `--permission-mode` 說明列出 FR-289-01 的值。
  - PERMISSIONS 段改寫 ommd `auto` 的說明，不再寫「auto-approve all」。

## 非功能需求（NFR）
- NFR-289-01：值解析是純本地查表，大小寫敏感、不 trim 以外的正規化。
- NFR-289-02：別名期間，每次使用舊值／舊鍵都在 stderr 印一行 deprecation，含替代寫法；`-p` 的 stdout（json／stream-json）不得混入 deprecation 文字。

## 驗收條件（AC）
- AC-289-01：`ommd -p go --permission-mode X --output-format stream-json`：
  - X ∈ {default, manual, acceptEdits, plan, auto, dontAsk, bypassPermissions} 時，exit 0，init `permissionMode` 依 FR-289-01（manual→default）；
  - X ∈ {Manual, acceptedits, bogus} 時，exit 1，stderr 列出允許值。
- AC-289-02：專案設定 `{"permissions":{"defaultMode":"acceptEdits"}}`，init 為 `acceptEdits`；`"dontAsk"`、`"manual"` 同理（manual→default）。
- AC-289-03：專案設定 `defaultMode: "bogus"` 時：
  - 模式為 `default`；
  - `ommd doctor` 的 Invalid settings 含 `permissions.defaultMode` 與 6 個允許值。
- AC-289-04（由 D-117 驗收）：設定 `defaultMode: "bypassPermissions"`；`"auto"` 同理：
  - 放在 project 或 local，且其他層都沒有設定時，init 為 `default`，stderr 有一行警告；
  - 放在 project，user 設定為 `acceptEdits` 時，init 為 `acceptEdits`，stderr 有一行警告；
  - 放在 user 設定時，init 為 `bypassPermissions`。
- AC-289-05：設定 `acceptEdits` 加 `--permission-mode plan`，init 為 `plan`。
- AC-289-06：`--permission-mode bypassPermissions` 加 deny `Bash(touch *)` 時，touch 未執行，tool_result 含 denied；ls 放行。
- AC-289-07：`--permission-mode auto`：
  - cwd 內 Write 與 touch 執行；
  - cwd 外寫入（如 `echo x > /tmp/…`）**未執行**，tool_result 含 `safety check` 字樣（對標 E 段）。
- AC-289-08：舊值／舊鍵（`--permission-mode accept`、`permissions.mode`、PascalCase）的行為依 OQ-1、OQ-2 裁決補寫。
  - PM 裁決後：別名期間，`--permission-mode accept` 等同 `acceptEdits`；`--permission-mode Manual`／`ACCEPTEDITS` 等大小寫不符但可對應到正式值者照常生效；設定 `permissions.mode` 在沒有 `defaultMode` 時生效、兩者都有時以 `defaultMode` 為準；PascalCase 設定值（`BypassPermissions` 等）對應到正式值。以上每一種都 exit 0 並在 stderr 印一行 deprecation（含正式寫法），`-p` 的 stdout 不混入。完全無法對應的值（`bogus`）照 FR-289-01／02 處理，不屬別名。

## 相依
- REQ-153：模式矩陣語意。本 REQ 取代其中「值域」相關敘述與 FR-153-21 的 `auto` 對照。
- REQ-043：`--permission-prompts auto` 別名移除須等本項部署。
- D-057：`-p` 套用 `--permission-mode`。
- D-058：settings 值大小寫，本 REQ 的 FR-289-02 涵蓋其目標狀態。
- REQ-065：doctor Invalid settings 格式。

## 建議里程碑
開放線（v0.9.0，依 backlog SA-307）。

## 優先序與規模
P2／S～M：值域、別名、鍵名屬 S；FR-289-05 的 `auto` 語意變更屬 M（要分類動作並改訊息）。

## 依賴關係圖
```mermaid
graph LR
  D057[D-057 -p 套用 permission-mode] --> R289[REQ-289 模式值域 SA-307]
  D058[D-058 settings 值大小寫] --> R289
  R153[REQ-153 模式矩陣] --> R289
  R289 --> R043[REQ-043 移除 prompts auto 別名]
```

## 開放問題
- **OQ-1（PM）CLI 舊值 `accept`**
  - 建議比照 REQ-043 B 案：`accept` 保留一版作為 `acceptEdits` 的別名，並在 stderr 印 deprecation，下一個 minor 移除。
  - `manual` 是 CC 正式值，不算舊值，保留。
  - ommd 現行不分大小寫：是否改為大小寫敏感（對標 CC，`Manual` 變成錯誤）？建議同樣給一版過渡。
- **OQ-2（PM）設定鍵 `permissions.mode` 與 PascalCase 值**
  - CC 不認 `permissions.mode`。
  - 建議：`defaultMode` 為正式鍵；`mode` 保留一版作為別名並印 deprecation；兩者都有時以 `defaultMode` 為準。
  - PascalCase 值（`BypassPermissions` 等）在 CC 屬無效值。D-058 修法是保留為 alias，與本 REQ 的對標方向相反。請 PM 決定別名期間是否接受並印 deprecation，或直接無效。
- **OQ-3（PM）project／local 設定的 `auto`、`bypassPermissions`**
  - CC 靜默忽略，doctor 也不警告。
  - ommd 是否照做，或額外在 doctor 提示（moda 例外，非 CC 行為）？SA 建議照 CC。
- **OQ-4（PM）ommd `auto` 語意變更**
  - FR-289-05 讓 `auto` 對需審查的動作改為拒絕（對標 CC 無分類器路徑），會改變現有 `--permission-mode auto` 使用者的結果；他們應改用 `bypassPermissions`。
  - 選項：
    - A：照 FR-289-05 對標 CC；
    - B：維持一律放行，但 `--help` 標示與 CC 不同（moda 例外，須理由）。
  - SA 建議 A：理由同 REQ-043 OQ-1 C 案被否決的理由——撞名而語意相反。
- **OQ-5（Lead）`auto` 的「低風險直接放行」範圍**
  - CC 實測：讀取（含 cwd 外）、cwd 內編輯與 fs 指令會放行。
  - 是否直接重用 ommd acceptEdits 的 ToolClass 分類，再加上 cwd 外的唯讀，由 Lead 決定。

### PM 裁決（2026-12-20）
- **OQ-1：`accept` 與大小寫都給一版過渡。** `accept` 保留為 `acceptEdits` 的別名；大小寫不符但可對應正式值的輸入（`Manual`、`AcceptEdits` 等）照常生效；兩者都在 stderr 印 deprecation，下一個 minor 版移除，之後大小寫敏感、`accept` 為 CLI 錯誤（對標 CC）。與 REQ-043 OQ-1 同一策略、同一移除時點。
- **OQ-2：`defaultMode` 為正式鍵；`permissions.mode` 與 PascalCase 值別名一版並印 deprecation。** 兩鍵並存時以 `defaultMode` 為準。D-058 的 alias 修法與本裁決一致（屬過渡期行為），但須補 deprecation；別名期滿後 PascalCase 為無效值（退 `default`＋doctor Invalid settings），`permissions.mode` 不再讀取。
- **OQ-3（已於 2026-12-22 改判，見下方）：照 CC，project／local 設定的 `auto`、`bypassPermissions` 靜默不生效，不加 doctor 提示。** 理由：產品原則對標 CC；此行為是安全邊界（防止 clone 下來的專案自行提高權限），不是 moda 平台需要。
- **OQ-4：選 A，`auto` 對標 CC。** 審查類動作在沒有分類器時拒絕，訊息對標 E 段。理由：與 REQ-043 OQ-1 否決 C 案相同——撞名而語意相反，且現行「一律放行」等同 `bypassPermissions`，要一律放行的使用者改用 `bypassPermissions`。此變更須寫入 changelog 的不相容變更說明；`--permission-prompts auto`（REQ-043 別名期內維持自動核准）不受本項影響。
- OQ-5 交 Lead，派工時裁決。

### Lead 裁決（2026-12-20）
- **OQ-5：重用 `oh-my-moda-config/src/permission.rs` 的 `classify_tool`／`ToolClass`，不另立分類表。** `auto` 模式在 deny／ask 規則（REQ-153）之後依分類決定：
  - `ToolClass::ReadOnly`（read／glob／grep）→ 放行，**不限 cwd**（對標 CC 實測：cwd 外讀取放行）。
  - `ToolClass::FsCommandInCwd`（bash fs 指令，所有路徑引數在 cwd 內）→ 放行。
  - `ToolClass::FileEdit`（write／edit）→ 只有 `file_path` 正規化後位於 cwd（或已設定的 additionalDirectories）內才放行；cwd 外 → 拒絕。
  - `ToolClass::Other`（其餘 bash、網路、MCP 等）→ 拒絕，`is_error`，訊息對標 E 段（含 `safety check`）。
  - 理由：classify_tool 已是 acceptEdits 的唯一分類來源，重用可確保 `auto` 放行集合不大於 acceptEdits＋cwd 外唯讀；FileEdit 的 cwd 檢查放在 `auto` 判斷內，不改 acceptEdits 現行行為（acceptEdits 是否也要限 cwd 屬另案，不在本 REQ）。
  - 實作位置：在 permission.rs 的模式判斷加 `auto` 分支；permission.rs 目前 427 行，若超過 500 行目標，`auto` 判斷另開 `permission/auto_mode.rs`，在 permission.rs 只留一行呼叫。補單元測試於 `permission/tests.rs` 或新子模組 tests，涵蓋四類＋cwd 內外 Write。
  - 驗收沿用 AC-289-07，另加：`--permission-mode auto` 下 Read cwd 外檔案放行；Write cwd 外路徑未執行、tool_result 含 `safety check`。

### PM 裁決（2026-12-22，取代 OQ-3 原裁決）
- **project／local 設定的 `auto`、`bypassPermissions` 仍不生效，但要在 stderr 印一行警告。** 比 CC 多。理由：ommd 現行會生效，靜默改變會讓既有腳本無從查因。
- **忽略後改用較低優先層的值，都沒有才是 `default`。** 依據：官方 https://code.claude.com/docs/en/permission-modes 寫的是沒有其他設定檔指定時，才以 Manual 啟動。
- FR-289-03、AC-289-04 由 SA-307 抽出為 D-117（High）先做。

## 變更紀錄
- 2026-12-20：初版（SA；PM 派工確認 REQ-153 是否足以作為 SA-307 的 REQ → 不足，另立本 REQ；CC 2.1.353 黑箱實測 A～E）。
- 2026-12-20：PM 採用（968c693c5），裁決寫入「PM 裁決」段與 AC-289-08：OQ-1 `accept` 與大小寫不符的值作為別名保留一版並印 deprecation；OQ-2 `permissions.defaultMode` 為正式鍵，`permissions.mode` 與 PascalCase 值作為別名保留一版並印 deprecation；OQ-3 project／local 設定的 `auto`／`bypassPermissions` 照 CC 靜默忽略；OQ-4 選 A（ommd `auto` 對標 CC 無分類器路徑）；OQ-5 交 Lead。
- 2026-12-22：依 PM 裁決修訂 FR-289-03、AC-289-04 與 OQ-3（印警告、改用較低優先層的值），改由 D-117 實作；與 REQ-293 FR-293-13 一致。
