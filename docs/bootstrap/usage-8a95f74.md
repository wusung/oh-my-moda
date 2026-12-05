# usage.md 教學實測報告 — 部署 ommd 8a95f74（2026-12-05）

- **任務**：USAGE-PROBE（交接單 `handoff/USAGE-PROBE-qa.md`，2026-12-05）— 依 `docs/usage.md` 逐段實測已部署 ommd，記錄與教學一致與否。
- **測試者**：qa（boot-test 改名）；測試全部在 herdr pane `wD:pDH` 執行。
- **沙盒**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-220738`（git main @ 5309e58；所有 ommd 測試皆在此目錄內執行）
- **ommd**：`ommd-moda`（`~/.local/bin/ommd-moda` → `~/.cargo/bin/ommd`）；`ommd --version` → `oh-my-moda-cli 0.1.0`
- **部署時間軸**（`~/.local/state/oh-my-moda/deployed.json`）：
  - `037e1d4`（22:0x 前；§1–§3 與 tut-a 於此版本執行）
  - `b698873`（2026-12-05 22:08:30；SA-174／BOOT-4；§4–§11 主體）
  - `8a95f74`（2026-12-05 22:30:23，D-018 互動回顯修復，sha256 `26f42f93…`；D-018 複驗、§6 不可讀層測試、Phase 2 收尾於此版本執行）
  - 未特別標註者，兩版本行為差異僅 D-018（互動逐鍵回顯），其餘行為一致。
- **已知環境干擾**：本機 `~/.claude/settings.json` 含無法解析的權限規則，**每次 ommd 啟動都印出兩行警告**（既有現象，非本次缺陷、非教學錯誤；未改該檔）。

## 結果總表

| 教學章節 | 實測結果 | 版本 |
|---|---|---|
| §1 安裝與啟動 | ✅ 一致（`--version`、`--list-models` 正常） | 037e1d4 |
| §2 互動與 `-p` | ✅ 一致（`-p` 布林旗標、`--output-format text/json/stream-json`、deprecated alias 警告如文） | 037e1d4/b698873 |
| §3 選擇模型 | ⚠️ 大致一致（`/model` 過濾、`/model <name>` 可切換、`--model` 不合規 exit 1、settings model 啟動即拒；**但 `--list-models` 不套用 availableModels 過濾、預設模型在 file 層 deniedModels 下仍啟動**） | 037e1d4/b698873 |
| §4 接續對話 | ❌ 多處不一致（`-c` 僅續接同 cwd default session；具名互動 session 全共用佔位 UUID；`--name`＋`-p` 靜默污染；`-r` 可用但 id 顯示佔位值） | b698873 |
| §5 權限 | ✅ 一致（`-p` 預設 deny、auto 放行、`deny` 規則優先於 auto） | b698873 |
| §6 CLAUDE.md | ✅ 一致（user→project→.claude→local→.claude.local 注入、git-root 派生、子目錄可見；新增：不可讀層降級為警告、其餘層正常注入） | b698873 / 8a95f74 |
| §7 Hooks | ⚠️ 大致一致（PreToolUse 可擋 Bash；Stop hook exit 2 需 **3 次**才強制結束，教學未載明且與一般認知 2 次不符） | b698873 |
| §8 OMD_BASH_TIMEOUT_SECS | ✅ 一致（`=2` 殺 sleep 10；`=0` 警告並用 30s 預設） | b698873 |
| §9 模型治理 | ⚠️ 大致一致（`--model` 不合規 exit 1；`/model` 過濾；file deniedModels→警告＋忽略；managed deniedModels 可擋預設模型啟動 exit 1；`--list-models` 不過濾⚠️） | b698873 |
| §10 記憶目錄 | ✅ 一致（git-root 派生、`OMD_MEMORY_DIR` 覆寫、`ommd memory list` 只看 cwd 編碼路徑） | b698873 |
| §11 fallbackModel（SA-174） | ✅ 一致（自動 fallback、429/4xx 不觸發、used 鏈上限 3、managed 優先；AC-174-01 於 8a95f74 複驗通過） | 8a95f74 |
| §12 已知問題 | ⚠️ 教學清單需增列：§4 佔位 UUID、Stop hook 次數、`--list-models` 不過濾 | — |

> 教學中標「未端到端實測」之段落（§2/§3 之外的各節）本次已全數實測；判定以實測為準。

## 各節實測明細

### §1 安裝與啟動 ✅
`ommd --version` → `oh-my-moda-cli 0.1.0`（exit 0）；`--list-models` 列出 4 個模型（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）。`--version` 與 `-v` 等價。

### §2 互動與 `-p` ✅
- `ommd-moda -p "請只回答數字：1+1=?"` → 印答案後 exit 0；stderr 含 `ommd: note: --print is non-interactive; tool calls denied by default`。
- `--output-format json` → stdout 單一 JSON 物件，含 `result`/`session_id`/`usage`/`subtype`，`jq -e .` 可解析；`jq -e '.result and .session_id and .usage'` 通過。
- `--output-format stream-json` → 每行獨立 JSON；首行 `type=system,subtype=init`（含 tools 陣列 `["bash","edit","read","write"]`）；末行 `type=result`。
- `--output-format yaml` → stderr `error: invalid value 'yaml' for '--output-format <FORMAT>'`＋合法值清單，exit 2。
- `--include-partial-messages`＋text/json → stderr `--include-partial-messages requires --output-format stream-json`，exit 2。
- `ommd --print "q"` → 仍可用；stderr 印 `--print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)`。
- `-p` 為布林旗標，不吞位置參數。

### §3 選擇模型 ⚠️
- `/model`（互動內）→ 清單含 `*` 標記目前模型，且**受 `availableModels` 過濾**；`/model gpt-oss-120b` → `Model switched to gpt-oss-120b`（下一輪生效）。
- `--model <不合規>` → exit 1，訊息列出合規清單；settings `model` 不合規 → 啟動即拒，exit 1。
- ⚠️ `--list-models` **不套用** `availableModels` 過濾（仍列全部 4 個）。
- ⚠️ file 層 `deniedModels` 含預設模型時：啟動僅印警告、仍可用（未 enforce）；同設定移入 managed settings 後 → **啟動被擋，exit 1**。教學 §9 未明示此差異。

### §4 接續對話 ❌（本輪最多問題）
測試指令與結果（沙盒內）：
```
$ ommd --session-id <uuid> -p "記住代號是 X-123"   # 建檔：Session: <uuid> (created)，回答 OK
$ ommd --session-id <uuid> -p "代號是什麼？"        # Session: <uuid> (loaded) → 回答 "X-123"（歷史注入生效）
$ ommd -c -p "剛剛的代號？"                        # 僅續接「同 cwd 的 default session」；
                                                    # 具名／--session-id／cwd=null 的 session 一律看不到
$ ommd -r <uuid> -p "…"                           # 可載入（含歷史注入）✅
$ ommd -r not-a-uuid                               # Error: session not found: not-a-uuid，exit 1（REQ-010 期望 exit 2 格式錯誤）
$ ommd -r 11111111-2222-4333-8444-555555555555     # session not found，exit 1 ✅（不建立檔案）
$ ommd -c                                          # 空目錄 → Error: no recent session to continue，exit 1 ✅
$ ommd --resume                                    # 非互動 → Error: --resume requires a session id or name in non-interactive mode，exit 2 ✅
```
- **具名互動 session 佔位 UUID**：`ommd --name tut-a`（互動，記住暗號後 /exit）→ 再 `ommd -c -p "剛剛的暗號？"` → **回答「沒有暗號」**（`-c` 沒接上）；`ommd -r tut-a -p "…"` 能答「藍鯨42」，但畫面顯示 `Session: 00000000-0000-0000-0000-000000000001 (loaded)`。**所有具名互動 session 共用佔位 UUID `00000000-0000-0000-0000-000000000001`**，互相覆蓋（cwd/name/last_used_unix 互相改寫），與教學「`-r <名稱>` 可接續」的體驗不符。（本缺陷已由 Lead 立案 **D-022**，見 backlog。）
- **`--name x -p` 靜默污染**：`--name`＋`-p` 會把內容寫入同一佔位 UUID 的 session 檔；之後 `-r x` 顯示 loaded 佔位檔而非預期行為；`--name` 與 `-p` 併用不應建立具名檔或應明確警告。
- `-r <name>`：可用，但顯示佔位 UUID。`--session-id` 路徑行為正確、歷史注入正常（REQ-010 AC-010-03 ✅）。
- `--no-session-persistence`：不留 session 檔 ✅。`--from-pr 1` → exit 1（未設 PR 後端，錯誤訊息明確）✅。
- **教學§4 未載明**：`-c` 的「最近」僅限同 cwd；具名/指定 id 的 session 需用 `-r <name|id>`；REQ-010 表列 AC 見驗收報告。

### §5 權限 ✅
- `-p` 預設 `deny`：工具一律拒絕（stderr 有 `tool calls denied by default` 提示）。✅
- `--permission-prompts auto`（僅沙盒）：工具放行 ✅。
- deny 規則優先級：`Bash(curl:*)` deny 規則 + `--permission-prompts auto` → **curl 被拒**（deny 優先於 auto）✅。

### §6 CLAUDE.md ✅
- 五層注入順序 user → project(git-root) → `.claude/` → local → `.claude.local` 依序生效（以各層 marker 字串驗證，回答同時含各層 marker）。
- git-root 派生：在子目錄 `sub/dir` 執行，仍解析到 repo 根 CLAUDE.md。✅
- **本次新增驗證（8a95f74）**：`.claude/CLAUDE.md` chmod 000 → ommd 仍啟動、stderr 印 `warning: cannot read CLAUDE.md layer 'project .claude/CLAUDE.md' at …: Permission denied (os error 13)`，**其餘層正常注入**（回答含 project marker，exit 0）。✅

### §7 Hooks（PreToolUse / Stop）⚠️
- PreToolUse hook（stdin JSON 含 cwd/session_id/tool_name/tool_input）被正確觸發 ✅（以 env dump hook 驗證 `OMD_NONINTERACTIVE=1` 於 `-p` 模式注入）。
- PreToolUse exit 2 → Bash 工具呼叫被擋，模型收到拒絕原因 ✅。
- Stop hook exit 0 → session 正常結束 ✅。
- ⚠️ **Stop hook exit 2 → ommd 連續觸發 3 次 Stop hook 才強制結束 session**，教學（與一般 CC 認知「2 次」）不符；文件需更新或實作對齊。

### §8 `OMD_BASH_TIMEOUT_SECS`（D-015）✅
- `OMD_BASH_TIMEOUT_SECS=2`＋`sleep 10` → 2 秒被殺，模型收到逾時錯誤 ✅。
- `OMD_BASH_TIMEOUT_SECS=0` → 啟動時警告，改用 30s 預設 ✅。

### §9 模型治理（SA-175）⚠️
- `--model <不在 availableModels>` → exit 1，訊息列出合規模型。✅
- settings `model` 不合規 → 啟動即拒，exit 1。✅
- `/model` 清單僅列 `availableModels` 內項目；`/model <name>` 切換成功 ✅。
- `--list-models` **不過濾**（列出全部）⚠️（教學未說明）。
- file 層 `deniedModels` → 啟動警告＋忽略（不 enforce）；managed 層 `deniedModels` → 預設模型被擋，**exit 1** ✅（fail-closed，符合預期）。
- 教學 §9 對 file/managed 差異描述不完整（需補「file 層僅警告不阻擋」）。

### §10 記憶目錄（D-016）✅
- auto-memory 寫入 git-root 派生目錄（`~/.claude/projects/<repo-encoded>/memory/` 或對應 oma 路徑，實測確認）✅；`OMD_MEMORY_DIR=<dir>` 覆寫生效 ✅。
- `ommd memory list` 僅列出**以 cwd 編碼**的目錄；跨目錄看不到其他專案的記憶（教學已註明，實測屬實）✅。

### §11 fallbackModel（SA-174，b698873 → 8a95f74）✅
- 對 529 primary：自動改用鏈上模型 `ok-b`，stderr 僅一行 `notice: model-fallback from=primary-model to=ok-b reason=http_529`，exit 0；請求順序 primary → ok-b。（8a95f74 複驗 AC-174-01 通過）
- 401/429/transport 拒絕 → 不觸發 fallback（SA-174 AC-174-04/05/06，b698873 實測）✅。
- 鏈長上限 3、去重、`["default"]` 展開、managed 優先於 file、過濾後全空→視同未設（含 `--fallback-model` 全被剔除退回 settings 鏈的裁決，已登錄 D-021）— 詳見 SA-174 驗收報告（ACCEPTANCE PASS）。

### §12 已知問題（教學現有 vs 本次發現）
教學已列（回顯、IUTF8）無異議。本次新增：

| # | 問題 | 嚴重度 | 歸屬 |
|---|---|---|---|
| U-1 | `-c` 只看同 cwd＋「最近」語意未載明；具名 session 需 `-r` | 文件缺漏 | platform（教學修正） |
| U-2 | 具名互動 session 共用佔位 UUID `00000000-…-0001`；`--name`＋`-p` 靜默寫入佔位檔 | ommd 缺陷（已立案 D-022） | ommd → lead |
| U-3 | Stop hook exit 2 → 3 次才強制結束（文件寫 2 次） | ommd 行為/文件不符 | ommd → lead（或教學更正） |
| U-4 | `--list-models` 不套用 availableModels 過濾 | ommd 缺陷或文件缺漏 | ommd → lead / platform |
| U-5 | file 層 `deniedModels` 僅警告不 enforce、`--list-models` 不過濾，教學 §9 未載明 | 文件缺漏 | platform（教學修正） |
| U-6 | `-r <非 UUID>` exit 1＋`session not found`；REQ-010 規範應為格式錯誤 exit 2 | ommd 缺陷（小） | ommd → lead |
| U-7 | teleport（SA-053）為 stub：`--teleport` 無任何傳送行為；裸 `--teleport`／未知有效 UUID 皆靜默建立佔位 session（有副作用） | ommd 缺陷／驗收 FAIL | ommd → lead（見 accept 報告） |
| U-8 | §10 `ommd memory list` 僅列 cwd 編碼路徑（教學已註明） | 文件已載明 | 無 |

## 測試副作用與未測項
- 測試產生的佔位 session 檔（`~/.moda/sessions/…`：7d1759e3…、00000000-…-0001、b6ad7a24…、dd4d4248… 等）留存於 sessions 目錄；不影響其他功能；可由 PM/lead 決定是否清理。
- §1–§3 於 037e1d4 執行，其餘於 b698873/8a95f74 執行；未逐一 re-run §1–§3 於 8a95f74（行為差異僅 D-018）。
- 互動模式完整打字體驗（逐鍵回顯）於 D-018 驗收另行記錄（見 accept-8a95f74.md）。
- SA-174 mock 測試 fixture 位於 `/tmp/sa174_mock.py`、`/tmp/sa174-settings.json`（可刪）。

## 結論
教學整體可用，§2、§5、§8、§10、§11 與實作一致；§4 有實質落差（U-1/U-2）、§7/§9 需補述（U-3/U-5）、`-r` exit code 與 REQ 規範不符（U-6）。ommd 側缺陷（U-2/U-3/U-4/U-6/U-7）已彙整回報 lead；教學修正建議（U-1/U-3/U-5）回報 platform。
