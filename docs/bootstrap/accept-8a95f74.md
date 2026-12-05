# SA 驗收報告 — 部署 ommd 8a95f74（2026-12-05）

- **任務**：補充 3（交接單 `handoff/USAGE-PROBE-qa.md`）— 依 SA 需求文件，對已部署 ommd 做驗收測試。
- **範圍**：(1) backlog 狀態 **Deployed** 全部；(2) 自舉 P0（REQ-012／BOOT-2／REQ-008／BOOT-3／REQ-010／模型可選）；(3) Done 但無 `docs/acceptance/<TaskID>.md` 者抽 5 項（SA-001／SA-011／SA-013／SA-016／SA-018）。
- **測試方式**：已部署二進位 `ommd-moda`（`~/.cargo/bin/ommd`，`oh-my-moda-cli 0.1.0`），沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261205-220738`，herdr pane `wD:pDH` 執行；以**實際行為**為準，不依程式碼判斷。REQ 原文見 `oh-my-moda/docs/requirements/sa/REQ-*.md`。
- **部署時間軸**：`b698873`（2026-12-05 22:08:30，SA-174/BOOT-4）→ `8a95f74`（22:30:23，D-018；sha256 `26f42f93…`；`deployed.json`）。Phase 2 測試橫跨兩版；行為差異僅 D-018（互動回顯）。標註「b698873」者於 22:08–22:30 測得；未標註者兩版本行為一致或於 8a95f74 複驗。
- **判定**：✅ 符合／❌ 不符合／⏭ 無法於 CLI 實測或未測（附理由）。
- **教學對照**：見 `docs/bootstrap/usage-8a95f74.md`（同批提交）。

---

## 一、Deployed 項目

### 1. SA-047 — `--remote-control`（REQ-047-remote-control.md）— b698873/8a95f74

| AC | 結果 | 實測 |
|---|---|---|
| AC-047-01 啟動後顯示連線資訊 | ✅ | `OMD_REMOTE_KEYS=testkey timeout 5 ommd-moda --remote-control` → `Remote control server listening on 127.0.0.1:15001 (session: bg-test)`（rc4.log） |
| AC-047-02 指定名稱生效 | ✅ | `--remote-control bg-test` → 輸出 `(session: bg-test)`（rc4.log）；`--remote-control` + `--remote-control-session-name-prefix mypre` → `session: mypre1796481787-132b2aff`（rc2.log） |
| AC-047-03 授權連線可互動 | ✅（連線層） | 持有 key 的 client：`Connected to remote control session: bg-test`（rc7.log）。未實測完整互動對話（client 端無互動腳本），互動語意以「連線建立成功」為準 |
| AC-047-04 未授權被拒 | ✅ | 無 key：`rc6.log` → client 收到 `server rejected authorization: UNAUTHORIZED`；無 key 啟動亦拒絕並提示 `--remote-control requires authorized keys…`（rc3.log，exit 非 0） |

**判定：AC 1/2/4 實測通過；AC-3 通過至「連線建立」層級。**

### 2. SA-048 — `--remote-control-session-name-prefix`（REQ-048-remote-control-prefix.md）

| AC | 結果 | 實測 |
|---|---|---|
| AC-048-01 prefix 生效 | ✅ | `--remote-control-session-name-prefix mypre` → session 名 `mypre1796481787-132b2aff`（rc2.log） |
| AC-048-02 `test-` → `test-<隨機>` 形式 | ✅（同上機制） | 同上輸出樣式（前綴＋時間戳＋隨機尾碼） |
| AC-048-03 未指定 prefix 用預設 | ✅ | 未加 prefix → `(session: default)`（rc5.log） |

**判定：通過。**（既有文件 docs/acceptance/SA-048.md 不存在——本份為首份實測記錄。）

### 3. SA-053 — `--teleport`（REQ-053-teleport.md）—— **❌ 不合格**

| AC | 結果 | 實測（皆 b698873/8a95f74） |
|---|---|---|
| AC-053-01 `--teleport` 應恢復一個 session 並進入傳送模式 | ❌ | 裸 `--teleport` → 直接建立**全新**佔位 session（`Session: dd4d4248-… (created for teleport)`＋`Teleport mode enabled`，tp7.log），印完 exit 0。恢復了錯誤的東西（不是「恢復一個 session」），且無傳送語意 |
| AC-053-02 `--teleport <session_id>` 傳送到指定 session | ❌ | `--teleport b6ad7a24-…`（既有 session）→ 載入後直接退出（tp2/3.log：印 `loaded`＋`Teleport mode enabled` 即結束；tp4：`loaded`＋「stdin is not a terminal」提示即結束）。不進入任何可互動的傳送模式；有 stdin 時直接秒退 |
| AC-053-03 傳送後可執行命令並看到目標 session 結果 | ❌ | `--teleport <id>` 後 positional prompt、`-p`、stdin 管線**全部被忽略**，無法在傳送上下文執行任何指令 |
| AC-053-04 系統應提供方式從傳送會話返回或繼續 | ❌ | 無任何傳送狀態／返回機制；`Teleport mode enabled` 僅為一行字 |

附帶發現：
- `--teleport <未知但合法 UUID>` → **靜默建立該 UUID 的佔位 session**（`00000000-0000-4000-8000-000000000000 (loaded)`，tp9.log），有檔案副作用且無警告。
- `--teleport not-a-uuid` → 格式驗證有效：`Error: --teleport session ID must be a UUID…`（tp8.log，exit 2）。此為唯一符合規格的路徑。
- `--teleport <id>` 互動模式（tp6.log）：可進入互動並續接該 session 內容（如 `TELEPORT-PROBE-99`），但與 `-r <id>` 無行為差異——「傳送」為純 stub。
- 對照：上一輪驗收（1bb7c8f，docs/acceptance/SA-053.md）為 flag 不存在之 FAIL；本輪 flag 存在但語意未實作，仍 FAIL。

**判定：四條 AC 全數不符。建議 backlog 撤回 Deployed／標 Redo。**

### 4. SA-059 — `--version`（REQ-059-version.md）

| AC | 結果 | 實測 |
|---|---|---|
| AC-059-01 `--version` 輸出版本並 exit 0 | ✅ | `oh-my-moda-cli 0.1.0`，exit 0 |
| AC-059-02 `-v` 同上 | ✅ | 同上 |
| AC-059-03 輸出不含額外內容 | ✅ | 僅一行 |
| AC-059-04 與其他選項併用時 `--version` 優先 | ✅ | `--version` 併其他旗標 → 印版本即退出 |

**判定：通過。**

### 5. BOOT-4 — 自舉（自舉驗收依 `docs/acceptance/BOOT-4.md`）

- 部署鏈驗證：`git merge-base --is-ancestor 4d25ed6 <deploy HEAD>` 成立（BOOT-4 提交含於 develop/main/b698873/8a95f74）；`git diff 8a95f74..HEAD -- oh-my-moda/crates` 為空。
- 文件 `docs/acceptance/BOOT-4.md` 已標 PASS（4d25ed6），與當前部署鏈一致。

**判定：通過（沿用既有驗收＋部署鏈複核）。**

### 6. D-004 — instance 測試不碰真實 herdr（缺陷修復）

- `crates/oh-my-moda-cli/src/instance.rs` 測試現全為 `#[ignore]`（需明確 `--ignored` 才執行），單元測試不再建立 swe-999 tab／寫真實 herdr。
- herdr tab 數 8→9 為使用者自建 tab 所致，與本項無關。
- 沿用 `docs/acceptance/D-004.md`（PASS）。**判定：通過。**

### 7. SA-174 — fallbackModel 備援模型鏈（REQ-174）

- 完整 16 條 AC＋FR-175-10 交叉驗證於 b698873 執行完畢（見 `docs/acceptance/SA-174.md`，ACCEPTANCE PASS；mock 以本地 HTTP server 固定回應 529/401/429/200）。
- 本輪（8a95f74）複驗 AC-174-01：primary 529 → 自動切 `ok-b`、`notice: model-fallback … reason=http_529` 單行、stderr 輸出、exit 0、請求序 primary→ok-b — **通過**。
- 已知未決項：D-021（`--fallback-model` 全被政策剔除時退回 settings 鏈，應視為未設）— PM 已裁決登錄缺陷，非 SA-174 驗收阻塞。
- **判定：通過（維持 PM 裁決）。**

### 8. D-018 — 互動模式逐鍵回顯（8a95f74）— PM 已驗收；本輪行為複驗

PM 驗收（2026-12-05，`docs/acceptance/D-018.md`）：ACCEPTANCE PASS（PTY 測試 4/4、全套 workspace 516/0）。本輪實機複驗：

| 項目 | 結果 | 實測 |
|---|---|---|
| 逐鍵回顯＋退格可編輯 | ✅ | `echo-probe-xxy` → 退格×2 → `zz` → 行尾顯示 `echo-probe-xzz`；早前 `echo-probe-abcdef` → 退格×3 → `echo-probe-abc` |
| 模型輸出期間輸入不重複回顯 | ⚠️ 部分 | 於模型處理期間鍵入的字元僅顯示一次（未見重複）；未做嚴格計時量測，標「部分驗證」 |
| session 結束後 ECHO 還原 | ✅ | timeout 結束後 `stty -a`：`echo echoe echok … icanon iexten` 全在、無 `-echo`（量測兩次，結果一致） |

**判定：與 PM 驗收一致；無新增缺陷。AC-2 的嚴格量測留待 PTY 套件（已在套件內）。**

---

## 二、自舉 P0

### 9. REQ-012 — 非互動模式 `-p`／`--print`（BOOT-1／BOOT-2 對應規格）

| AC | 結果 | 實測（b698873/8a95f74） |
|---|---|---|
| AC-012-01 `-p` 布林＋位置參數 | ✅ | `ommd-moda -p "1+1=?"` → 答案 exit 0；旗標不吞位置參數 |
| AC-012-02 `--output-format json` 單一 JSON＋jq 可解析 | ✅ | `j.out`：單一 JSON 物件；含 `result/session_id/usage/subtype=success/is_error=false`；`jq` 可解析 |
| AC-012-03 無 TTY 不卡提示、快速退出 | ✅（行為） | 所有 `-p` 測試於捕獲輸出（非 TTY）執行，皆於逾時內完成且無互動提示殘留；未以 pty 對照組逐一計時 |
| AC-012-04 hook 可偵測非互動（`OMD_NONINTERACTIVE=1`） | ✅ | PreToolUse hook 以 env dump 實測含 `OMD_NONINTERACTIVE=1`（/tmp/ommd-env.log） |
| AC-012-05 `--help` exit 0 | ✅ | exit 0（完整輸出存 /tmp/ommd-help.txt） |
| AC-012-06 stream-json：init 首行、result 末行唯一、JSONL 合法 | ✅ | `sj.out`：首行 `type=system,subtype=init`（含 tools/cwd/model）；逐行合法 JSON；末行 `type=result` |
| AC-012-07 include-partial-messages 語意與錯誤訊息 | ✅ | 搭配 text：exit 2＋stderr `--include-partial-messages requires --output-format stream-json`（ipm2.err）；搭配 stream-json：正常輸出含 stream_event 序列 |
| AC-012-08 deprecated alias | ✅ | `ommd --print "q"` 可用；stderr `warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)`（alias.err） |
| AC-012-09 mock 端點驗證 stream-json 序列 | ⏭ | 本輪未跑 REQ-012 專用 mock；SA-174 mock 驗證了 fallback 而非事件序列規格；建議補測或沿用 SA-174 mock 框架補做 |
| AC-012-10 非法 `--output-format` → exit 2＋合法值清單 | ✅ | `--output-format yaml` → `error: invalid value 'yaml' … [possible values: text, json, stream-json]`，exit 2（yaml.err） |

**判定：9/10 實測通過；AC-012-09 未測（⏭）。REQ-012 核心功能可用。**

### 10. REQ-010 — session 續接

| AC | 結果 | 實測 |
|---|---|---|
| AC-010-01 `-c` 續接最近 session（-p 路徑） | ✅（-p）／⏭（互動） | `-c` 續接同 cwd default session 成功；互動路徑未逐條重測 |
| AC-010-02 `--resume <id>` | ⚠️ | 合法既存 id：`Session: <uuid> (loaded)`＋回答含歷史（X-123，sid2.log）✅；未知 UUID → `session not found: <id>` exit 1（tp11.log）✅；**非 UUID（`not-a-uuid`）→ `session not found`、exit 1**（ruuid.log）— 規範要求「格式錯誤 exit 2」，**不符** ❌ |
| AC-010-03 歷史注入（session-id 雙輪） | ✅ | 輪1 `--session-id <uuid> -p "記住：代號是 X-123"`（created）→ 輪2 同 id `-p "代號是什麼？"` → 只回 `X-123`（sid1/sid2.log） |
| AC-010-04 超長歷史截斷標記 | ⏭ | 未構造超預算 fixture |
| AC-010-05 空目錄 `-c` → exit 1＋stderr 訊息 | ✅ | `Error: no recent session to continue`，exit 1（emptyc.log）；cwd 間不相互續接（具名/異 cwd session 對 `-c` 不可見，見 usage 報告 §4） |
| AC-010-06 裸 `--resume` 非互動 → exit 2＋提示 | ✅（非互動）／⏭（互動選單） | `bareR.log`：`Error: --resume requires a session id or name in non-interactive mode (usage: --resume <id|name>)`，exit 2（bareR.log）；互動選單未測 |
| AC-010-09 注入位置（system 之後、當前輸入之前） | ⏭ | 未擷取實際訊息陣列驗證 |
| AC-010-10 `--bg` | ⏭ | 不在本輪範圍（自舉 P0 未列；REQ 本身列為背景會話範圍） |
| AC-010-11 互動 `--resume` 選單 | ⏭ | 未測 |
| AC-010-12 截斷以訊息組為單位 | ⏭ | 未測 |

**判定：核心注入鏈路 ✅；一項 exit-code 偏差（AC-010-02，REQ 明示 exit 2、實作 exit 1，與 `--teleport` 的格式驗證 exit 2 形成不一致）；其餘 AC 未測。**

### 11. REQ-008 — CLAUDE.md ／記憶注入（Memory）

範圍依「Phase 1 §6 五層注入測試」＋本輪補測（8a95f74）：

| AC | 結果 | 實測 |
|---|---|---|
| AC-008-01 三層 fixture marker 全注入 | ✅ | 五層（user→project→.claude→local→.claude.local）marker 皆出現在回答（§6，b698873）；git-root 派生、子目錄可見 |
| AC-008-02 無 CLAUDE.md 仍正常啟動 | ⏭ | 未逐條重測（啟動路徑多次實跑未見因缺檔失敗） |
| AC-008-03 不可讀層降級（警告＋其餘層注入） | ✅ | `.claude/CLAUDE.md` chmod 000 → `ommd` 啟動、stderr：`warning: cannot read CLAUDE.md layer 'project .claude/CLAUDE.md' … Permission denied (os error 13)`；其餘層正常（回答含 `PROJ-LAYER-OK-11`），exit 0（8a95f74，本輪新測） |
| AC-008-04 resume 路徑同樣注入 | ⏭/⚠️ | sid2.log 證明 session-id 載入後歷史注入；CLAUDE.md 於 resume 路徑的注入未單獨隔離驗證 |
| AC-008-05 注入順序 user→project→local | ✅（行為） | 五層 marker 同時可見且模型遵循順序輸出（§6）；未以 prompt dump 逐位元驗證 |
| AC-008-06 `ommd memory list` 對齊 MEMORY.md | ⏭ | 實測：`ommd memory list` 僅列 cwd 編碼路徑；未對 MEMORY.md fixture 核對 |
| AC-008-07 print/互動/resume 三路徑注入一致 | ⏭ | 未做三路徑對拍 |

**判定：核心注入鏈路 ✅（含本輪新補的不可讀層降級）；數條 AC 未逐條驗證。**

### 12. BOOT-3 — Hooks（REQ-004 / REQ-030 對應；Phase 1 §7）

| 項目 | 結果 | 實測 |
|---|---|---|
| PreToolUse 觸發（stdin JSON：cwd/session_id/tool_name/tool_input） | ✅ | env-dump hook 收到完整 payload；`OMD_NONINTERACTIVE=1` 存在 |
| PreToolUse exit 2 阻擋 Bash | ✅ | exit 2 → 工具被拒、模型收到拒絕原因、session 繼續 |
| Stop exit 0 正常結束 | ✅ | session 正常結束 |
| Stop exit 2 強制結束次數 | ⚠️ | 實測 **連續 3 次** Stop hook 後才強制結束（教學與一般認知為 2 次）— 行為與文件不一致，非崩潰 |
| 沙盒外層 power：hook 內 `OMD_*` 可讀 | ✅ | 同上 |

**判定：核心能力 ✅；Stop 次數與文件不符（⚠️，已列入 U-3）。**

### 13. BOOT-2 — 工具迴圈（Write→Edit→Bash 閉環）

- 以 `toolloop_probe.txt` 實測：模型依序 Write（建檔）→ Edit（改內容）→ Bash（驗證），全程無人工介入，最終檔案內容為 `ALPHA/beta/gamma`（預期 `ALPHA/beta/gamma`）✅。
- 多工具連鎖（Read＋Edit＋Bash）穩定完成；未再觀察到 BOOT-PROBE 報告的「耗盡迭代上限」情形（該缺陷已由 BOOT-2 修復，本輪未復發）。

**判定：通過。**

### 14. 模型可選（P0；REQ-029/REQ-175 面）

| 項目 | 結果 | 實測 |
|---|---|---|
| `--model <不合規>` → exit 1＋合規清單 | ✅ | §3/§9 |
| settings `model` 不合規 → 啟動即拒 exit 1 | ✅ | §3 |
| `/model` 清單受 `availableModels` 過濾 | ✅ | §3/§9 |
| `--list-models` 不過濾 | ⚠️ | 列全部 4 模型（教學未載明） |
| file 層 `deniedModels` → 警告＋忽略；managed 層 → 預設模型啟動即拒 exit 1 | ✅（行為）／⚠️（語意） | file 層僅警告不 enforce（fail-open）；managed 層 fail-closed |
| `fallbackModel` 鏈（SA-174） | ✅ | 見本報告「一、7」 |

**判定：P0「模型可選」核心可用；file 層 deny 不生效為已知語意（教學 §9 需補述 U-5）。REQ-175 逐條 AC 未在此展開（SA-174 已涵蓋其 fallback 面）。**

---

## 三、Done 無驗收檔 — 抽樣 5 項

### 15. SA-001 — 內建工具（REQ-001-builtin-tools.md）

| AC | 結果 | 實測 |
|---|---|---|
| AC-001-01 Read | ✅ | 讀檔正確（多次測試） |
| AC-001-02 Write | ✅ | toolloop_probe.txt 建立成功 |
| AC-001-03 Edit | ✅ | Edit 修改成功 |
| AC-001-04 Bash | ✅ | `pnpm`/`curl`/`sleep`/`ls` 等皆可 |
| AC-001-05 Glob | ⚠️ | 無獨立 Glob 工具；模型以 `bash`（`find`/`fdfind`）完成同等功能 |
| AC-001-06 Grep | ⚠️ | 無獨立 Grep 工具；以 `rg` 經 Bash 完成 |
| AC-001-07 WebFetch | ❌ | **無 WebFetch 工具**（`system` init 事件 tools 陣列：`["bash","edit","read","write"]`）；模型改用 `curl` 取得 `http://127.0.0.1:8898/marker.txt` 內容（webfetch.log 實測取得 `LOCAL_MARKER_7Q9`），但 AC 明文要求 WebFetch 工具 |

**判定：❌ 不符（WebFetch 缺；Glob/Grep 以 Bash 替代、非工具實作）。Backlog 標 Done 與實作不符。**

### 16. SA-011 — `--settings` / `--setting-sources`（REQ-011-config-layers.md）

| AC | 結果 | 說明 |
|---|---|---|
| AC-011-01 `--settings ./custom.json` | ❌ | `error: unexpected argument '--settings' found`，exit 2 |
| AC-011-02 `--setting-sources user,project` | ❌ | 同上 exit 2（`--setting-sources` 不存在） |
| AC-011-03 `--settings '{"theme":"dark"}'` | ❌ | 同上 exit 2 |
| AC-011-04 合併語意 | ❌ | 旗標不存在，無從驗證 |
| AC-011-05 `--strict-mcp-config`＋`--settings` | ❌ | `--strict-mcp-config` 存在；`--settings` 不存在 |

**判定：❌ 不符 — 旗標整組不存在於已部署 binary。Backlog 標 Done 與實作不符。**
（ommd 以 `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE` 環境變數＋五層 CLAUDE.md 落實設定分層，但該介面與 REQ-011 規範之 CLI 不同。）

### 17. SA-013 — `--allowed-tools` / `--disallowed-tools`（REQ-013-tool-allowlist.md）

| AC | 結果 |
|---|---|
| AC-013-01 `--allowed-tools "Bash,Edit"` | ❌ `unexpected argument '--allowed-tools'`，exit 2 |
| AC-013-02 `--disallowed-tools "Bash"` | ❌ 同上 |
| AC-013-03 `Bash(git *)` 樣式 | ❌ 旗標不存在 |
| AC-013-04 無效名稱容錯 | ❌ 旗標不存在 |
| AC-013-05 顯示當前 allow/deny 清單 | ❌ 無此 CLI |

**判定：❌ 不符 — 旗標整組不存在。Backlog 標 Done 與實作不符。**
（現行等效機制：`permissions.deny` 規則於 settings＋`--permission-prompts deny/auto`，但不等於 REQ-013 規範。）

### 18. SA-016 — `--debug` / `--debug-file`（REQ-016-debug.md）

| AC | 結果 |
|---|---|
| AC-016-01 `--debug` 啟用 debug | ❌ exit 2（`unexpected argument '--debug'`） |
| AC-016-02 `--debug=hooks,mcp` 過濾 | ❌ 同上 |
| AC-016-03 `!hooks` 排除過濾 | ❌ 同上 |
| AC-016-04 `--debug-file <path>` | ❌ exit 2（`unexpected argument '--debug-file'`） |
| AC-016-05 `--debug-file` 隱含啟用 | ❌ 旗標不存在 |
| AC-016-06 debug 狀態查詢 | ❌ 無對應 CLI |

**判定：❌ 不符 — 旗標整組不存在。Backlog 標 Done 與實作不符。**
（`OMD_DEBUG` 等環境變數除錯通道存在與否，REQ-016 明文要求的是 `--debug` CLI；不以 env 替代驗收。）

### 19. SA-018 — `--verbose`（REQ-018-verbose.md）

| AC | 結果 |
|---|---|
| AC-018-01 `--verbose` 增加細節 | ❌ `unexpected argument '--verbose'`，exit 2 |
| AC-018-02 互動模式額外診斷 | ❌ 旗標不存在 |
| AC-018-03 verbose 狀態查詢 | ❌ 無對應 CLI |
| AC-018-04 核心功能不受影響 | ⏭ 旗標不存在，無從驗證 |
| AC-018-05 非 verbose 輸出較少 | ⏭ 同上 |

**判定：❌ 不符 — 旗標不存在。Backlog 標 Done 與實作不符。**

---

## 四、不合格彙總

| # | 項目 | 不合格 AC | 性質 | 建議歸屬 |
|---|---|---|---|---|
| 1 | **SA-053**（Deployed） | AC-053-01/02/03/04 全數 | teleport 為 stub；裸用/未知 UUID 建立佔位 session（副作用）；positional/-p/stdin 全忽略 | ommd 缺陷 → lead；backlog Deployed 標記應撤；PM 裁決後可標 Redo |
| 2 | **SA-001**（Done，無驗收檔） | AC-001-07（WebFetch）；05/06（Glob/Grep 無獨立工具） | 功能缺失；Backlog Done 不實 | pm 裁決 backlog；補件 or 標 Redo；缺 WebFetch 同時牽動 REQ-001（P0） |
| 3 | **SA-011**（Done，無驗收檔） | AC-011-01~05 | 旗標整組不存在 | pm 裁決；backlog 校正 |
| 4 | **SA-013**（Done，無驗收檔） | AC-013-01~05 | 旗標整組不存在 | pm 裁決；backlog 校正 |
| 5 | **SA-016**（Done，無驗收檔） | AC-016-01~06 | 旗標整組不存在 | pm 裁決；backlog 校正 |
| 6 | **SA-018**（Done，無驗收檔） | AC-018-01~05 | 旗標不存在 | pm 裁決；backlog 校正 |
| 7 | **REQ-010** AC-010-02 | 非 UUID `-r` 回 exit 1＋`session not found`（規範 exit 2） | exit-code 偏差（與 `--teleport` 的格式驗證 exit 2 不一致） | ommd 缺陷 → lead（併入 D-022 或另立） |
| 8 | BOOT-3/Stop hook | exit 2 → 連續 3 次才強制結束（文件 2 次） | 文件/實作不一致 | lead 裁決（改實作或改文件） |

**P0 結論**：REQ-012 ✅（缺 AC-012-09）、BOOT-2 ✅、REQ-008 ✅（含本輪新驗的不可讀層降級；數條 AC ⏭）、BOOT-3 ✅（Stop 次數 ⚠️）、REQ-010 ⚠️（exit-code 偏差）、模型可選 ✅。**P0 核心可用，但 REQ-010 有已確認的規範偏差。**

**Done 抽樣結論**：5 項中 **4 項（SA-011/013/016/018）旗標整組不存在、1 項（SA-001）WebFetch 缺失**——此 5 項的 backlog「Done」與部署 binary 不符，需 pm 裁決更正狀態。

---

## 五、附註

1. **版本歸屬**：b698873（22:08）涵蓋 §4–§11 主體與 SA-059/047/048/053/012/010/008 測試；8a95f74（22:30，D-018）為 AC-174-01 複驗、D-018 複驗、AC-008-03 新測、以及本報告收尾。兩版間無行為差異（8a95f74 僅含 echo 修復）。
2. **未測清單**：AC-012-09（mock 事件序列）、AC-010-04/09/10/11/12（截斷、注入位置、背景會話、互動選單）、AC-008-02/06/07、AC-012-03 的 pty 對照組、SA-047 AC-3 完整互動。這些不影響上述判定，但應列入下一輪。
3. **測試副作用**：產生佔位/測試 session 檔若干（`7d1759e3-…`、`00000000-0000-0000-0000-000000000001`、`b6ad7a24-…`、`dd4d4248-…`、`74a3c482-…`、`c0dace17-…`）於 `~/.moda/sessions/`；測試 session `TELEPORT-PROBE-99`、`X-123` 內容僅測試字串。清理與否交 pm/lead。
4. **文件**：本報告不修改任何程式碼、REQ、usage.md；所有發現僅記錄於此。
5. 與 `docs/acceptance/SA-174.md`（SA-174 PASS）、`docs/acceptance/D-018.md`（PM 已驗收）、`docs/acceptance/BOOT-4.md` 結論一致之處直接沿用，不重複仲裁。
