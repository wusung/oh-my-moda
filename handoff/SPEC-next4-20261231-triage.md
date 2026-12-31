**From:** lead　**To:** triage
**Task:** 規格第五輪：安全項優先，並清查舊的 Pending 項目

# 項目（依序，每完成一項就通知 lead）

1. **D-153（Medium，安全）**：`ommd` 執行 `git` 時沒有移除使用者的金鑰，repo 的 git hook 讀得到。先在目前部署版重現（假金鑰、暫存 repo），列出所有執行 `git` 的位置，再寫規格。
2. **D-230（Medium）**：沙箱命令執行期間同時執行 `/permissions add`，規則可能寫進專案的 `ommd.json`。先確認目前版本是否仍會發生。
3. **舊 Pending 清查**：下列項目可能已由其他任務完成，或已不適用。逐項讀程式並在需要時用部署版實測，分成「已完成，交 qa 驗收」「部分完成，列出缺的條文」「未做」「與 Claude Code 不符，建議 pm 否決」四類，附證據（檔案與行號或輸出）：SA-010、SA-019、SA-070、SA-068、SA-069、SA-167、SA-189、SA-193、SA-195、SA-218、SA-219、SA-235、SA-236、SA-239、SA-243、SA-244、SA-411、D-120。
4. **SA-385、SA-386**（外掛的命令與代理，REQ-333 第 2、3 批）：以分支 `SA-384-swe-20262788` 合入後的狀態為基準寫規格與分批。

# 每項規格要有

- 現況與根因（檔案與行號）、重現步驟與輸出、逐檔改法、每個 commit 的範圍、與進行中分支的衝突。
- 測試清單：每個「沒有發生」都有只差一個條件的對照。
- 查過既有裁決（REQ、backlog、`handoff/`）是否已有相反的決定，並附出處。
- 需要 pm 或 lead 決定的事，附預設做法。

# 限制

- 不在本機跑 `cargo test`／`cargo build`。重現只用已部署的 `ommd`，前景執行並包 `timeout`；隔離 HOME、假金鑰；沙盒放在 git repo 以外。
- 不對真實 repo（含主 tree 的 `.git`）做實驗；不改程式碼、不改 backlog。
- 規格寫在本檔 Reply 之後，標題用 `###`。

## Reply

Received（triage）。

### 1. D-153：**已完成，不需派 swe；交 pm 判定**

部署版 `0.0.0-main.g9e9f5210c`。腳本與輸出：`/home/ubuntu/Workspace/ommd-sandbox/triage-d153/{d153.py,d153b.py,d153.out,d153b.out}`。沙盒不在 git repo 內；環境從空白組起，只放假值、只記變數名稱；`--trust-workspace`。

| 驗收項 | 結果 |
|---|---|
| `--worktree` 觸發的 `post-checkout` | `SENSITIVE_ENV_VARS` 11 個金鑰名全部不存在 |
| `EnterWorktreeTool` 觸發的 `post-checkout` | 同上 |
| 假 `git`（`ls-files`、`rev-parse`、`status`、`remote get-url`） | 同上 |
| 假 `gh`（`/code-review 1` 的 `pr diff`） | 同上；`GH_TOKEN`、`GITLAB_TOKEN` 保留 |
| 對照 | 同一 hook／假工具看得到清單外變數，證明記錄方法有效 |

（第 12 個 `OMMD_TRUST_WORKSPACE` 未放假值，未驗。`glab`、外掛 `git clone` 未實跑，讀碼同走 `sensitive_command`：`code_review/git.rs:39-43`、`git_install.rs:93`。）

**現況（讀碼）：** `src/` 內的外部程式只經 `config/src/env/subprocess.rs`；`git` 在 `repo_git.rs:48,80,116`、`local_rules/ignore.rs:25,45`、`git_install.rs:93`。保留金鑰的 `ommd_self_command` 只有 `background/{attach,respawn,daemon}.rs` 用。
**下一步：** backlog D-153 改由 pm 依上表判定，不需改程式。

#### 另外兩項發現（不屬 D-153）
1. **自訂標頭未移除（建議 pm 另登錄，Medium）：** `OMMD_CUSTOM_HEADERS`／`ANTHROPIC_CUSTOM_HEADERS` 是 ommd 會送給模型端點的標頭（`env.rs:24`），可能含 `Authorization`；hook、`git`、`gh`、Bash 都讀得到。CC 預設是否移除**未驗**（`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` 為選用，REQ-073 `:609` 記 ommd 沒有）。預設建議：sa 查 CC 後決定；若不移除，`docs/usage.md` 寫明。
   同時可見的 `CLAUDE_CODE_OAUTH_TOKEN`、`AWS_BEARER_TOKEN_BEDROCK`、`ANTHROPIC_FOUNDRY_*` 等，讀碼只見列在 MCP 展開的憑證名單（`credential_names.rs`），未見 ommd 用來認證；是否比照移除由 pm 決定，預設不動。
2. **工具名：** 模型呼叫 `EnterWorktree`（CC 名稱）得到 `No such tool available`，ommd 註冊名是 `EnterWorktreeTool`。相關 D-069；請 pm 確認是否已涵蓋。

### 2. D-230：**目前版本仍會發生**

**實測（部署版 `9e9f5210c`，隔離 HOME、本機 stub、tmux）：** 沙箱開啟、背景 Bash 執行中下 `/permissions add deny …` → 寫進專案 `ommd.json`，命令結束後該檔永久留下。對照只差 `sandbox.enabled=false` → 寫 `~/.ommd/settings.json`。腳本與輸出：`/home/ubuntu/Workspace/ommd-sandbox/triage-d230/{stub.py,run.sh,d230.out}`。

**根因（讀碼，`crates/`）：** 沙箱為遮罩不存在的設定檔建佔位檔（`oh-my-moda-agent/src/tool/sandbox/mounts.rs:159-178`、`placeholder.rs:33`）；`oh-my-moda-config/src/permission_rules.rs:403-428` `writable_settings_path()` 只看檔案存在，`ommd.json` 排最前，甚至勝過使用者真實的 `.claude/settings.json`；改寫後內容非佔位，`release()` 保留（`placeholder.rs:246-270`）。同一判定的寫入者：`/permissions add`／`remove`、`/statusline`、`ommd statusline`、`autocompact`、`import`。12-23 之後本體沒有改過；試跑 commit `ef4c4b6a5` 未合入。前景命令中的指令會排到回合結束，只有背景命令、同目錄另一行程或殘留佔位檔會觸發。

**Commit 1（本體）：** 新檔 `config/src/sandbox_placeholder.rs`（`JSON_MARK`、`is_placeholder`、`settings_exists`）；`lib.rs` 依序加 mod；`placeholder.rs:33` 共用常數；`permission_rules.rs:407-423` 兩迴圈改用 `settings_exists`。
**Commit 2（REQ-322 剩餘）：** 新檔 `permission_rules/destination.rs`（`OMMD_SETTINGS_FILE` 否則本機層）；`slash_commands.rs:401`（776 行，少改）、`settings/inspect.rs:124` 改用；拒符號連結、新檔 0600、**既有檔與佔位檔原地寫入不可改名取代**、新建時 `after_create`；`docs/usage.md:5289`。

| 測試（`cli/tests/it/d230_sandbox_placeholder.rs`） | 對照（只差一個條件） |
|---|---|
| `ommd.json` 為佔位時 `autocompact 50%` 寫使用者層 | 內容改 `{}`：寫 `ommd.json` |
| `.claude/settings.json` 真檔、`ommd.json` 佔位：寫真檔 | `ommd.json` 改 `{}` |
| 背景沙箱命令中 `/permissions add` 不寫 `ommd.json`（無 bwrap 略過） | `sandbox.enabled=false` |
| （C2）有 `ommd.json` 時寫本機層、原檔不變 | 設 `OMMD_SETTINGS_FILE` |
| （C2）背景命令之後寫 `settings.local.json` 仍被擋 | 寫一般檔案成功 |
| （C2）`settings.local.json` 是連結：拒寫 | 一般檔案 |

**衝突：** `SA-050-swe-20262787`／`-20262795` 最大（`permission_rules.rs`、`inspect.rs`、`autocompact.rs`、`statusline.rs`），建議排在 SA-050 第 2 批後並保留 `restricted::check_write()`；D-254（`placeholder.rs`）、SA-127（`inspect.rs`）、SA-366（`slash_commands.rs`）小。
**相反條文：** REQ-322 要求改專案 `.gitignore`／非 git 寫使用者層／原子改名；REQ-316（FR-316-15、17，OQ-5）與現行程式為全域忽略、寫 cwd 本機層。原子改名與沙箱遮罩衝突。
**待裁決（預設）：** pm：依 REQ-316 並修訂 AC-322-03～05；舊 `ommd.json` 規則 `remove` 找不到時提示查 `/permissions list`。lead：既有檔原地寫；兩 commit 同一 PR，SA-050 未合可先出 Commit 1。

**另案（建議 lead 立安全項；讀碼推定，未實測）：** 「不再詢問」以改名取代寫 `settings.local.json`（`config/src/local_rules.rs:122-132`）。主機端改名會卸掉沙箱內對該路徑的掛載，執行中的背景命令可能因此能改寫設定檔。`mcp/session_load/local_choices.rs` 同樣寫法。

### 3. 舊 Pending 清查（18 項）

除 SA-019 外都只有讀碼（HEAD `dadd604f8`），未執行。各 ID 在 backlog 只有一列，沒有重複殘列。`crates/oh-my-moda-` 省略。

**總計：** 交 qa／pm 結案 5、部分完成 5、未做 3、建議否決 5。

#### 已完成，交 qa 驗收（或 pm 直接結案）
| ID | 證據 | 要驗／下一步 |
|---|---|---|
| SA-010 | `cli/src/app.rs:494-575`、`session_helpers.rs:222`、`commands/background/daemon.rs:53-113`；測試 `session_named_uuid.rs:205` | 重跑 AC-010-02，補從未驗過的 AC-010-10（`--session-id U -p` 後 `--bg --resume U "…"`：印 `backgrounded ·`、第二個請求含前文、不產生新會話）。撤銷「作廢」註記（`handoff/SA-010-round-limit-lead.md` 只針對 PR #37） |
| SA-068 | `cli/src/commands/import.rs`、`dispatch.rs:83`；SA-088 於 v0.11.0-rc.1 PASS | pm 以 SA-088 結案 |
| SA-239 | `agent/src/subagent/builtin.rs:16`、`agent.rs:537,611`、`subagent/startup.rs` | 驗 AC-239-04（D-169，#984）、AC-239-01／03；併 SA-250／D-169 |
| SA-244 | `code_conventions/prompt.rs`、`agent.rs:636`；測試 `prompt/tests.rs:69-85` | 驗 AC-242-04；併 SA-252（已 Deployed） |
| SA-411 | `cli/src/args.rs:92`、`default.rs:313`；`tests/it/interactive_eof.rs` | 驗 AC-020-01、FR-020-03；AC-020-02 與預設互動衝突，sa 修訂 |

#### 部分完成，缺的條文
| ID | 缺 |
|---|---|
| SA-069 | 主體 SA-089／D-165 已驗。AC-069-05 要求以「無 project data」為理由，`commands/purge.rs:162-165` 印的是 path does not exist；FR-069-06 要 exit 1，同檔 `:167` exit 0（sa 確認本意）；AC-069-19 無測試；AC-14～18（SA-344，#994、#1029 已合）未驗 |
| SA-167 | `config/src/settings/hook_policy.rs:106-175` 已做 settings 來源。缺：FR-167-04(3)／07 managed `enabledPlugins`（`hooks/src/hook.rs:329` 連應強制啟用者一起停）、FR-167-11／NFR-167-02 `--debug` 清單、FR-167-01／AC-167-03 警告；FR-167-09 依賴 REQ-164 |
| SA-189 | 缺：FR-189-08／AC-189-07 `.worktreeinclude`；位置統一（`cli/src/setup.rs:84` 仍用 `.ommd-worktrees`）。子代理隔離另立 SA-391 |
| SA-193（只算 WebFetch 直接模式） | 缺：FR-193-01(b) `prompt`、02（body 上限、userinfo、重導 10 次應 5）、03（User-Agent、Accept、HTML 轉 Markdown、拒二進位）、04 停用變數、05／07 結構化錯誤與中繼資料 |
| SA-243 | 主體 SA-251 rc.2 PASS。缺 AC-241-04(i)／05(i) 文字斷言測試與 (ii) 統計驗收 → 本列 Superseded，餘併 D-336 |

#### 未做
- **SA-019（建議提高優先）：** `args.rs:281-284` 收下 `--dangerously-skip-permissions` 後沒有任何讀取點。**部署版實測：有無旗標，Bash 都被「需要核准」擋下，也沒有任何警告**（`/home/ubuntu/Workspace/ommd-sandbox/triage-d153/sa019.out`）。`--allow-dangerously-skip-permissions` 不存在。CC 此旗標為略過權限（REQ-019）。實作要一併處理 REQ-050 R11、REQ-173。方向偏嚴，不是漏洞；REQ-293 AC-293-01 與它不衝突。
- **SA-195：** 只有舊 `todowrite`，沒有 `TaskCreate` 等四工具。D-336 明確把清單更新留給本項。
- **D-120：** worker stdin 為 null（`daemon.rs:114`），無連線端點、無 `waiting`；FR-036-11～20 全缺。前置 D-118、SA-303 已合，可派。附帶：`ommd --bg` 不帶 prompt 印「send a prompt to start」但 worker 隨即結束（`daemon.rs:65`，讀碼）。

#### 建議 pm 否決
| ID | 理由 | 既有相反裁決 |
|---|---|---|
| SA-070 | FR-070-01 把 `--allowed-tools` 當限制清單；CC 是免詢問清單（`docs/acceptance/SA-013.md` pm 已裁定），已由 SA-013 交付 | `handoff/SA-070-exclude-pm.md:6`「需求未取消」，需明確推翻 |
| SA-218 | REQ-218 稱 CC 有 `forward-subagent` 子命令，唯一來源是 `ommd --help`（自我引用）；CC changelog 只見 `--forward-subagent-text` 旗標。**CC 無此子命令屬推定** | backlog 12-07 pm 稱符合 CC。若保留則為部分完成：不載入 `--agents` 與代理檔、錯誤時 exit 0 |
| SA-219 | 實作寫死工作區 `wD` 與 pane ID，是本專案開發工具，不是 moda 平台需求（AGENTS.md 例外不成立） | backlog 12-06 pm 稱平台需求 |
| SA-235 | REQ-235（12-31）已裁定移除該旗標 | 本列改 Superseded，移除由 D-356 PR-1 追蹤 |
| SA-236 | CC 無此子命令（backlog 12-31 重核） | 否決時一併決定現有 `subagent` 子命令去留（只存記憶體） |

### Lead 追加（2026-12-31）：SA-417 實作規格，High，排在其餘項目之前

pm 已採用（併入 REQ-287：FR-287-12～15、AC-287-14～17；OQ-4、OQ-5 照預設）。現象：MCP 工具的 schema 頂層有 `anyOf` 或內容不合法時，ommd 原樣送出，整個請求被端點以 400 拒絕。

請寫到可以直接派工：根因位置（檔案與行號）、要改的檔案、commit 切分、必過測試（每個「沒發生」都要有只差一個條件的對照）、與 SA-396、SA-415、SA-427 等施工中項目是否改到同一個檔。完成後通知 lead。

### SA-417 規格（可派；建議等 SA-416 合入）

基準 main `ac10ee218`，路徑以 `oh-my-moda/crates/` 為根。

**部署版實測（`9e9f5210c`）：** 假 MCP 伺服器的根層 `anyOf`、`type: "strin"` **原樣送出**；138 字元名稱**已不送出**並印警告（`tool/mcp/naming.rs:52-63`，依端點 moda 64／Anthropic 128）。名稱那半不用改。輸出：`/home/ubuntu/Workspace/ommd-sandbox/triage-d153/{sa417.py,sa417.out}`。端點回 400 依 CC 文件，未對 moda 實測。

#### 根因與唯一改點
`oh-my-moda-agent/src/tool/mcp/server_tool.rs:45-48` 原樣回 `inputSchema`，`naming.rs:32-44`、`catalog.rs:50-55` 不檢查。主迴圈、壓縮、子代理（`tool/agent.rs:506`、`subagent/mcp_run.rs:71`）、token 估算、stream-json init 全部取自 `catalog.tools`，**只改 `Catalog::set_server`**。供應商轉換層不用改。ToolSearch 尚不存在（SA-183，日後讀同一清單）。

#### 改法
- **新檔 `tool/mcp/schema.rs`**（攤平放 `schema/flatten.rs`，測試 `schema/tests.rs`）：`adapt(definition: &mut Value) -> Result<(), String>`。順序：無 `inputSchema` 用現行預設 → 根非物件或 `type != "object"` 排除 → 無 `$schema` 或 2020-12 以 `jsonschema::draft202012::meta::validate` 驗（相依已有）→ 根 `allOf`／`anyOf`／`oneOf` 攤平 → 根屬性名須 `[a-zA-Z0-9_.-]{1,64}` → 攤平結果再驗。
- 攤平：`properties` 合併（同名異義寫 `{"anyOf":[甲,乙]}`）；`required`：`allOf` 聯集，`anyOf`／`oneOf` 取根∪分支交集；根加 `additionalProperties:true`、移除組合字、保留 `$defs`；只解本地 `$ref` 並限深度；description 前綴用 REQ／實測文字（`at least one of: (a) or (b).`、`exactly one of`、allOf 句、無參數組句）。
- `catalog.rs` `set_server`：`assign` 後對複本跑 `adapt`，失敗移入 `excluded` 並加 `problems`（stderr `MCP server 's': tool 't' not registered: <原因>`）。`servers` 保留原始清單；每次整批重算，`list_changed` 與 HTTP 重連自然復原（FR-287-15）。
- `instructions.rs:89-92` 併入 `# Unavailable MCP Tools`（文案照 `ommd-sandbox/sa-tmp/sa-417/out/cc-3.txt`；只列 schema 排除者）。名稱與原因是第三方資料：去控制字元、轉義 `<`、加引號、限長。
- 另：`mod.rs` 掛模組、`docs/usage.md`（約 1389 行）、stub `cli/tests/fixtures/sa305_mcp_server.py` 加 `STUB_SCHEMAS`、更新 `server_tool.rs:13` 註解。

#### Commit（一個 PR）
1. schema＋攤平＋排除＋接線＋單元測試（400 於此修好）。2. 模型告知段。3. 整合測試、stub、文件。

#### 必過測試（`cli/tests/it/sa417_mcp_schema.rs`，沿用 `sa305_support`）
| 斷言 | 對照（只差一個條件） |
|---|---|
| 根層三種組合字不出現在請求，屬性齊、有前綴 | 放在 `properties.n` 內層：逐字不變 |
| 根無 `type` 的 `anyOf` 不送 | 加 `type: object` |
| 根 `type: string` 不送 | `object` |
| 屬性 `bad key!` 不送 | `good_key` |
| 65 字元屬性名不送 | 64 |
| `type: "strin"` 不送 | 只加 draft-07 `$schema` |
| 有排除：stderr 每工具一行、請求含排除段 | 全合規兩者皆無；stdout 兩者都無訊息 |
| 兩分支 required 不同 → `[]` | 都要 `a` → `["a"]` |
| 子代理請求不含壞工具（沿用父代理、內嵌 MCP 各一） | schema 合法時出現 |
| `list_changed` 修好後回到清單、排除段消失 | 未修仍排除 |
| stream-json init `tools` 不含 | 合法時含 |

另：AC-287-17（呼叫攤平工具，arguments 原樣送到 stub）；AC-287-14 三工具根層要有 `type: object`；單元測試涵蓋同名異型、`$ref` 與循環、非物件分支、原因含 `<`／控制字元；既有超長名稱測試照過。

#### 衝突與大小
**SA-416 同改 `catalog.rs`、`mod.rs`、stub、`tests/it/main.rs` → 先合 SA-416。** SA-384 `tool/mcp/mod.rs` 一行（小）。SA-415、SA-396、SA-427 無；SA-116、SA-220 只有登記行。`catalog.rs` 198、`mod.rs` 235 行，基準檔不需改。產品約 250、測試約 450 行。

#### 待裁決（預設，不擋派工）
- pm／sa D1：REQ 寫分支 required 不進 `required`，實測單分支 `anyOf` 輸出 `["a"]` → **用根∪交集**，sa 改條文（多分支共同必填的 CC 行為未實測）。
- lead D2：子代理不收排除段（仍過濾、stderr 照印）。D3：`--bare` 只印 stderr。D4：`--permission-prompt-tool` 指向被排除工具仍可呼叫（走原始清單）。
- pm D5：`/model` 換端點後名稱上限仍是啟動值（讀碼）→ 另登錄。
- 附記（未查證）：`--json-schema` 的 StructuredOutput 可能有同類 400 風險。

### 4. SA-385／SA-386（REQ-333 外掛命令與代理）：**等 SA-384 合完才派**

順序 SA-384 PR-A → PR-B → SA-385 → SA-386，各一 PR（三者互斥，`handoff/BLOCKED-audit-20261231-pm.md:78`）。只有讀碼，現況輸出是推論。`A`＝`crates/oh-my-moda-agent/src`、`C`＝`crates/oh-my-moda-cli/src`，行號取自 `SA-384-swe-20262788` 的 `593480940`（工作區乾淨、落後 main 12、無 PR；PR-A 已放行，**PR-B 未開始**）。

**兩個陷阱：** (1) 移除「未支援」警告列後，只有命令或代理的外掛會變 `no plugins found`，且 SA-384 設計的 `--json` `agents`／`commands` 取自 `unsupported::counts` 會歸零（改用 `discover().len()`）。(2) `C/interactive.rs:110` 套 `--agent` 早於 `:128,131` 載入外掛。
**安全：** SA-386 不可直接沿用代理檔解析（會套用 `hooks`、`mcpServers`、`permissionMode`）。

#### SA-385 命令（FR-333-14、15；約 250＋300 行）
現況：`A/plugin/loading.rs:28-57` 不找 `commands/`，`A/skill_catalog/sources.rs:101` 只掃技能目錄，`unsupported.rs:17-18` 只警告；`/demo:about A B` 原文送模型。
- 新檔 `A/plugin/component_paths.rs`（兩批共用：manifest 路徑須 `./` 開頭且 canonicalize 後在外掛內，否則整個外掛不載入，FR-333-04）、`A/plugin/commands.rs`＋tests。
- 改 `A/plugin.rs`（欄位、手寫 `Clone`）、`plugin/loading.rs`（`:156` 同名外掛時略過命令）、`skill_catalog/sources.rs`（先推技能後推命令，同名技能勝，`mod.rs:106`）、`unsupported.rs`、新檔 `C/commands/plugin/validate/commands.rs`。
- 命名：`commands/db/migrate.md` → `demo:db:migrate`；manifest 有 `commands` 就不掃預設目錄。
- 掃描限深度、項數、檔案大小，排除 FIFO，讀檔時重查仍在外掛內；**不要沿用 `scan_commands`**（跟隨符號連結、無上限）。
- Commit：探索＋單元測試 → 接目錄 → 警告、validate、`tests/it/sa385_plugin_commands.rs`、`docs/usage.md`（`:5414`）。
- 開工前 sa 實測 CC 的 manifest `commands` 物件欄位命名；`-p` 現況依 `BLOCKED-audit:81` 重測。

| 測試 | 對照（只差一個條件） |
|---|---|
| `-p /demo:about A B` 送內文 | 不帶 `--plugin-dir`：原文 |
| `--safe-mode` 不展開 | 拿掉旗標 |
| manifest 宣告後不掃 `commands/` | 拿掉鍵 |
| 同名只出現技能 | 刪技能 |
| 路徑／符號連結指向外掛外：不載入 | 指向內 |
| 第二個同名外掛命令不載入 | 改名 |
| `user-invocable: false` 不送 | `true` |
| `Skill(demo:about)` deny 擋下 | 規則改名 |
| 內嵌命令無 `allowed-tools`（`-p`）：無標記檔 | 加規則 |
| 參數含 `` !`touch x` `` 不執行 | 同命令寫在命令檔且獲准 |
| 只有 `commands/`：validate exit 0 | 移除檔：exit 1 |
| frontmatter 壞：exit 1 | 修正 |

#### SA-386 代理（FR-333-12、13；約 220＋350 行）
- `A/subagent/files/parse.rs:46` 拆共用 `parse_map`＋外掛入口，**驗證前剝除 `permissionMode`、`hooks`、`mcpServers`、`initialPrompt`**；缺 `name` 用檔名。
- 新檔 `A/plugin/agents.rs`＋tests、`C/commands/plugin/validate/agents.rs`；改 `plugin.rs`、`loading.rs`（`register_agent_type`，同名略過）、`unsupported.rs`。
- `C/interactive.rs` 把外掛載入移到 `--agent` 之前（行數不增，基準 197）；`C/session_agent.rs:227` 加短名解析（多個相符 exit 1 列名，抽小函式）。
- 不改 `agent.rs`（800 行）；`default.rs::run` 超標不可加行（`-p` 順序本來就對）。
- 外掛代理 `from_repo = true`，沿用 `child_model.rs:42`、`session_agent.rs:143` 禁止換供應商。
- Commit：解析＋探索 → 登記、順序、短名 → 警告、validate、`tests/it/sa386_plugin_agents.rs`、文件。

| 測試 | 對照 |
|---|---|
| 外掛代理 `permissionMode: acceptEdits`：`touch` 仍需核准 | 同檔放受信任的 `.claude/agents` |
| 外掛代理的 hook、內嵌 MCP 無啟動紀錄，`initialPrompt` 不送 | 同檔作使用者代理 |
| `--agent demo:toppy` 生效（互動、`-p`） | 不帶外掛 exit 1 |
| 兩外掛同短名 exit 1 | 只載一個 |
| 使用者同名優先 | 刪掉 |
| `Agent(demo:toppy)` deny：清單與呼叫皆無 | 移除規則 |
| 他供應商 `model` 沿用會話模型 | 同供應商 |
| `tools: [Read]` 無 Bash | 加 Bash |
| 壞 YAML 不載入、其他照常；路徑離開外掛整個不載入 | 修正 |

#### 衝突
SA-384 PR-A（同檔，合後開工）、PR-B（`validate.rs`、`install.rs`，先合）；#1122、#1097、#1121 同改 `interactive.rs`，SA-386 開工前 rebase；SA-083、SA-387 同改載入與代換，排序由 lead。`sa383_unsupported_components.rs`、`unsupported/tests.rs` 斷言要跟著改。

#### 裁決與待定
- 相反處：REQ-332 FR-332-14、20～24 讓代理檔的 hooks／MCP 生效，REQ-333 FR-333-13 要求外掛代理忽略，以後者為準。
- **pm（未回覆照預設）：** 忽略欄位執行期警告（各外掛一行「不會執行」）；不可換供應商；`omitClaudeMd` 照 REQ-332；子目錄代理名 `demo:<子目錄>:<name>`（CC 未驗）；設定 `agent` 可用短名、`Agent` 工具不行；`agents/` 無 frontmatter 檔靜默略過；安裝時告知內嵌命令另登錄。
- **lead：** `--bare --plugin-dir` 的 `/demo:x` 不展開另登錄（推論）；`ommd subagent` 未載外掛不在本批；不在 PR-B 之前做 SA-385。
- **需知：** 命令的 `allowed-tools` 可讓其內嵌命令不經詢問執行（`-p` 亦同），外掛技能現況即如此。

### Lead 追加（2026-12-31）：SA-418 實作規格，排在 SA-417 之後

條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-404-subagent-output-scan.md`。採用與兩個 OQ 已請 pm 裁決；規格先照預設寫（掃描與框架同批、先做前景路徑）。

- 掃描寫成獨立模組，讓 SA-428（背景回報）、SA-427（部分輸出）、`SendMessage` 恢復後的回報之後可以共用。
- 盤點 ommd 自己注入模型的控制標籤（FR-404-07），清單寫進規格。
- `tool/agent.rs` 約 798 行，接近上限；寫明新程式放在哪個檔。
- 核對與 SA-427（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-lead.md`）是否改到同一段，給出先後。
- 找出會因為加上框架與縮排而失敗的既有測試，逐條列出。

### Lead 追加（2026-12-31）：SA-019 實作規格，High，排在 SA-417 之後、SA-418 之前

pm 已採用：`--dangerously-skip-permissions` 照 Claude Code 略過權限。規格要涵蓋：

- 與 `bypassPermissions` 模式走同一條路徑，不另寫一份判定。
- 略過之後仍然有效的限制要逐條列出並附測試：明確的 `deny`、受管理設定停用此模式、安全模式、刪除防護、以 root 執行時的限制。以 REQ-019、REQ-050 R11、REQ-173 為準；條文沒寫的，標為待 sa 查 Claude Code。
- `--allow-dangerously-skip-permissions` 與首次使用的確認畫面是否在範圍內，依條文寫明。
- 每個「仍被擋下」都要有拿掉該限制後會執行的對照；「沒有執行」以命令的副作用證明。
- 與 SA-415、D-346 是否改到同一個檔。

### Lead 裁決 D-230 與另案（2026-12-31）

- D-230：採用。既有檔與佔位檔原地寫入；兩個 commit 同一張 PR，排在 SA-050 第 2 批合入之後。需求面兩點已轉 pm。
- 另案（改名取代 `settings.local.json` 會不會卸掉沙箱的掛載）：先實測再立項，**排在 SA-417 之後、SA-019 之前**。在 git repo 以外的隔離 HOME，用部署版做：沙箱內的背景命令持續嘗試改寫 `settings.local.json`，期間在主機端觸發「不再詢問」的寫入，看之後命令能不能寫進該檔。對照只差一個條件：不觸發寫入時仍被擋下。`~/.ommd.json`（`local_choices.rs`）同樣測一次。
- 成立就在本檔寫明根因、修法與必過測試，並以 High 通知 pm 登錄；不成立就寫明證據。
