# 驗收實測 SA-209-swe-ommd-edit-failure-defect（REQ：無，defect；條件來源 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-swe-20261858.md Acceptance Criteria；部署 ommd @ c5ad76799；qa 實測 2026-12-20 04:08、04:11 兩次；腳本 oh-my-moda/tests/acceptance/SA-209-swe-ommd-edit-failure-defect.sh）

驗收條件（抄自交接單 Acceptance Criteria）：
1. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（CI 仍為最終判定）。
2. ommd Edit 指令對 MCP 設定檔不再回傳 "String not found in file"，不導致 agent 卡在重試。
   - 拆成 3 個黑箱情境：2-1 CRLF `.mcp.json`、2-2 UTF-8 BOM＋CRLF `.mcp.json`、2-3 LF 對照組；每情境檢查 a 無 "String not found"、b Edit 呼叫 1～2 次且只用 read/edit（未卡重試）、c 檔案正確修改且換行／BOM 保留。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | cargo check / cargo test 通過 | 無（非黑箱，CI 判定） | `SKIP 1 編譯/單元測試由 CI 判定，非黑箱` | ⏭ |
| 2-1 | CRLF `.mcp.json` 多行 Edit 不回 String not found、不卡重試 | `ommd -p --permission-prompts auto --tools Read,Edit --max-turns 8 --output-format stream-json --verbose "<先 Read，再一次 Edit 跨 command/args/timeout 三行，node→npx、30→60>"`，jq 解析 tool_use/tool_result，od 檢查檔案 | 第 1 次：read→edit×3，三次 tool_result 皆 `{"error":"String not found in file: \"command\": \"node\",\n      \"args\": ...}"`，結果 `Agentic loop aborted: no progress detected — tool 'edit' was called 3 times consecutively with identical arguments`，檔案未改（CR=9 LF=9，仍 node/30）。第 2 次：read→edit×3 皆 String not found→read→第 4 次 edit 模型改用 `\r\n` 的 old_string 才成功，但 new_string 用 `\n`，檔案變混合換行（CR=7 LF=9）。`FAIL 2-1.a/2-1.b/2-1.c` 兩次皆同 | ❌ |
| 2-2 | BOM＋CRLF `.mcp.json` 同上 | 同上 | 第 1 次：read 後上游串流錯誤 `failed to read stream from 127.0.0.1: error decoding response body`，未呼叫 edit（環境雜訊）。第 2 次：read→edit×3，三次皆 String not found（第 3 次模型把 `\\r\\n` 字面字元塞入 old_string 仍失敗），rc=1，檔案未改（CR=9 LF=9 BOM=yes，仍 node/30）。`FAIL 2-2.a/2-2.b/2-2.c` | ❌ |
| 2-3 | LF 對照組（回歸） | 同上 | 兩次皆 read→edit×1，`{"success":true}`，檔案 npx/60、CR=0 LF=9。`PASS 2-3.a/2-3.b/2-3.c` | ✅ |

## 不符合與疑點
- #2-1、#2-2：實際——模型依 Read 輸出以 `\n` 組多行 old_string，ommd Edit 對 CRLF 檔回 `String not found in file`，模型以相同參數重試 3 次後被 no-progress 偵測中止（即缺陷原始症狀「卡在重試」）；預期（對標 Claude Code Edit 行為與交接單條件）——CRLF／BOM 檔以 LF old_string 可比對成功、寫回保留原換行風格，一次 Edit 完成。
- 根因疑點（部署內容，非黑箱證據，僅供 PM 參考）：修正 PR #405 的合併 commit `1299990db`（2026-12-19 23:31）**不是**本輪部署 `c5ad76799`（2026-12-20 02:57）的祖先：`git merge-base --is-ancestor 1299990dbfc8 c5ad76799` → rc=1；`git show c5ad76799:oh-my-moda/crates/oh-my-moda-agent/src/tool/edit.rs` 無任何 `\r`／BOM 處理，僅 `0 => Err(anyhow!("String not found in file: {}", old_string))`。`1299990db` 是 main（940b7df55）的祖先。即本輪部署的 ommd 不含此修正，backlog 標 Deployed 與實際部署不符；需在含 `1299990db` 的版本重新部署後重驗。
- #1：編譯／單元測試屬 CI 判定，qa 不以 swe 報告為證據，未黑箱驗證。
- 單行 old_string（不跨行）對 BOM＋CRLF 檔的 Edit 於探測時可成功（BOM、CRLF 皆保留），故缺陷只在跨行 old_string 時觸發；MCP 設定修改常跨行，仍屬條件 2 範圍。
- 2-2 第 1 次的上游串流錯誤屬環境雜訊，以第 2 次結果為準。

QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-20 04:27）
- 核對結果：qa 證據充分（附腳本），跨行 old_string 對 BOM＋CRLF 檔 Edit 失敗屬實；但受測 rc.3 不含修正：PM 核對 `git merge-base --is-ancestor 1299990db main` → 0、對 c5ad76799 → 1（PR #405 改 crates，需部署才生效）。本輪 FAIL 反映部署缺口，不能判定修正本身。
**分類：** 需求待釐清 —— 修正已合入、待 v0.9.0 部署後重驗；不屬 v0.8.0 線（triage 裁決不併入：只影響 CRLF／BOM 檔跨行 Edit，急迫性低），不派 dev。
**釐清完成：** 2026-12-20 04:27 PM —— 不需重派：修正 PR #405（1299990db）已在 main，隨開放線 v0.9.0-rc.1 出版；backlog 改回 In Progress（已合入、未部署），v0.9.0 rc 部署後由 lead 標 Deployed，qa 重驗條件 2。REQ：無變更
ACCEPTANCE FAIL

## 重驗（v0.9.0-rc.1，部署 ommd @ eddb77829；qa 實測 2026-12-20 18:36、18:37 兩次；腳本 oh-my-moda/tests/acceptance/SA-209-swe-ommd-edit-failure-defect.sh）
腳本改版：模型改為 127.0.0.1 stub（隨機假金鑰、記錄請求，`OMMD_MODEL=qa-sa209-model`），劇本固定為 read → edit（多行 old_string 跨 command/args/timeout 三行）→ 遇錯以相同參數重試（最多 3 次，重現原症狀「卡在重試」）→ 成功回 SA209-DONE；`-p --permission-mode acceptEdits --tools Read,Edit --output-format stream-json`。新增 2-4：old_string 依 AGENTS.md §4.1 B.2「逐字複製 Read 輸出」——Read tool_result 本身含 `\r\n`（實測 9 處），故 old_string 帶 `\r\n`。前提：`git merge-base --is-ancestor 1299990dbfc8 eddb77829` → 0（修正 PR #405 已在部署版）。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | `cargo check --workspace --tests`／`cargo test --workspace --no-fail-fast` 通過（CI 判定） | `gh run view 50612565003 --repo wusung/oh-my-moda`（＋`--log --job 156172133052`）；腳本內在假 HOME 下無 gh 認證 → `SKIP 1` | run 50612565003 checkout `eddb77829fe391a30b262db2ab605b572908b972`，build-test ✓；nextest `Summary 1721 tests run: 1721 passed, 1 skipped`，含 `tool::edit::tests::edits_crlf_preserves_line_ending`、`edits_utf8_with_bom` PASS；`ommd-ci: end nextest=0 doctest=0` | ✅ |
| 2-1 | CRLF `.mcp.json`，old_string 以 LF 串接 | 腳本 `case_run 2-1 crlf crlf nobom` | `rc=0 stub 回 edit 次數=1`；tool_result `{"success":true}`；od：npx／60、CR=9 LF=9。`PASS 2-1.a/2-1.b/2-1.c` | ✅ |
| 2-2 | UTF-8 BOM＋CRLF `.mcp.json`，old_string 以 LF 串接 | `case_run 2-2 bomcrlf crlf bom` | `rc=0 edit 次數=1`、`{"success":true}`、CR=9 LF=9，但檔頭 BOM 被移除：`FAIL 2-2.c bomcrlf：檔案結果不符（CR=9 LF=9 BOM=no；預期 crlf/BOM=yes）`；`PASS 2-2.a/2-2.b` | ❌ |
| 2-3 | LF 對照組（回歸） | `case_run 2-3 lf lf nobom` | `rc=0 edit 次數=1`、`{"success":true}`、CR=0 LF=9。`PASS 2-3.a/2-3.b/2-3.c` | ✅ |
| 2-4 | CRLF `.mcp.json`，old_string 逐字複製 Read 輸出（含 `\r\n`） | `case_run 2-4 crlfcopy crlf nobom crlf` | `rc=1 stub 回 edit 次數=3`；tool_result：`{"error":"String not found in file:       \"command\": \"node\",\r\n      \"args\": ...}` ×2，第 3 次 `not executed: agentic loop stopped (no progress detected)`；檔案未改（node／30）。`FAIL 2-4.a/2-4.b/2-4.c` | ❌ |

兩次執行（沙盒 20261220-183530 不含 2-4、20261220-183658 含 2-4）結果一致：2-1、2-3 PASS；2-2.c FAIL。

### 不符合與疑點
- 上一輪 ❌ 2-1（CRLF＋LF old_string）：**已修好**——一次 Edit 成功、CRLF 保留。
- 上一輪 ❌ 2-2（BOM＋CRLF）：**部分修好**——不再回 String not found、不重試（2-2.a/b ✅），但寫回時 BOM 被移除（2-2.c ❌）。預期（上一輪驗收同一判準、交接單 Scope「處理編碼／換行差異」）：寫回保留原 BOM。原始碼佐證（非黑箱）：`git show eddb77829:oh-my-moda/crates/oh-my-moda-agent/src/tool/edit.rs` 第 99 行 `strip_bom` 後，`write_preserving`（第 109、113 行）只還原 `\r\n`，未寫回 BOM。
- 新 ❌ 2-4（回歸）：Read tool_result 原樣含 `\r\n`；依 AGENTS.md §4.1 B.2 逐字複製時 old_string 帶 `\r\n`，Edit 回 `String not found in file`，以相同參數重試後被 no-progress 偵測中止、rc=1、檔案未改——即本缺陷原始症狀。上一輪（c5ad76799，修正前）模型改用 `\r\n` old_string 可成功，故屬 PR #405 引入的回歸。原始碼佐證：第 102 行只把檔案內容 `replace("\r\n", "\n")`，第 74 行 `content.matches(old_string)` 未同樣正規化 old_string／new_string。預期（對標 Claude Code Edit）：Read 顯示什麼、old_string 就能照抄比對成功，CRLF 與 LF 寫法皆可。
- #1：本機沙盒禁止 cargo，依 CI run 50612565003（headSha eddb77829）判定；腳本在假 HOME 下無 gh 認證，輸出 `SKIP 1`，CI 證據由 qa 於真 HOME 以 gh 直接查得。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` sha256 前後一致（前 b449219efb2d0382／ce00c07b06190236，後相同；只比 hash）。腳本內 rsha 在 MODA_ENV_CHILD_HOME 假 HOME 下顯示「不存在」，不作證據。
- 已知干擾 D-070／D-073／D-074：本項改用 `--permission-mode acceptEdits`，stub 分類器請求 0 次；未以 D-073 提示判定。

QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-20）
- 核對結果：只判最後一段「重驗（v0.9.0-rc.1）」。
  - 腳本 main:oh-my-moda/tests/acceptance/SA-209-swe-ommd-edit-failure-defect.sh 存在；修正 PR #405（1299990dbfc8）是部署 eddb77829 的祖先。
  - #1、2-1、2-3 ✅。
  - 2-2.c ❌：寫回時 BOM 遺失。
  - 2-4 ❌：old_string 照抄 Read 輸出（含 `\r\n`）時回 String not found，重試後被 no-progress 中止，等於原始症狀。這是 PR #405 引入的回歸。
  - PM 核對 `git show eddb77829:oh-my-moda/crates/oh-my-moda-agent/src/tool/edit.rs` 屬實：
    - `read_normalized` 呼叫 `strip_bom` 後沒有記錄有無 BOM，`write_preserving` 只還原 CRLF；
    - 檔案內容已轉成 LF，但第 74 行 `content.matches(old_string)` 沒有對 old_string／new_string 做同樣的換行正規化。
- Redo 範圍：
  1. 記錄並寫回原 BOM；
  2. old_string／new_string 先做相同的 `\r\n`／`\r` → `\n` 正規化再比對與替換；
  3. 補測試：BOM＋CRLF 寫回保留 BOM、old_string 含 `\r\n` 比對成功。

ACCEPTANCE FAIL
**分類：** 實作缺陷 —— 條件 2-2.c（BOM 寫回遺失）、2-4（old_string 含 CRLF 的回歸）。

## 重驗（v0.9.0-rc.5，部署 1618e19a8）

- qa 實測 2026-12-22；受測執行檔 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`（並行槽），`--version`＝`oh-my-moda-cli 0.9.0-rc.5`，腳本開頭核對，不符即停止。
- 指令：`env -i PATH=… HOME=<沙盒>/SA-209-swe-ommd-edit-failure-defect/runhome QA_EXPECT_VER=0.9.0-rc.5 timeout 300 bash oh-my-moda/tests/acceptance/SA-209-swe-ommd-edit-failure-defect.sh <沙盒>/SA-209-swe-ommd-edit-failure-defect <執行檔>`；沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261222-215955/SA-209-swe-ommd-edit-failure-defect`，完整輸出 `/home/ubuntu/Workspace/ommd-sandbox/20261222-215955/SA-209-swe-ommd-edit-failure-defect.log`。
- 環境：假 HOME、隨機假金鑰、模型請求只送 127.0.0.1 stub；不經 `moda_env.py`（它會讀金鑰檔）。真實 `~/.ommd/settings.json` 大小與修改時間前後相同。

| # | 驗收條件 | 驗證方式 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | cargo check／test 通過（以 CI 判定） | CI run 51072804720（headSha 1618e19a8） | build-test success：1861 passed、1 skipped，`nextest=0 doctest=0` | ✅ |
| 2-1 | CRLF 檔，old_string 用 LF | read → edit | 1 次成功；npx／60；CR=9 LF=9 | ✅ |
| 2-2 | BOM＋CRLF 檔，編輯後保留 BOM（2-2.c） | 同上，檢查檔頭 | 1 次成功；CR=9 LF=9；BOM 保留（前次 ❌，已修好） | ✅ |
| 2-3 | LF 對照組 | 同上 | 1 次成功；CR=0 LF=9 | ✅ |
| 2-4 | CRLF 檔，`old_string` 含 `\r\n` | 同上 | 1 次成功；CR=9 LF=9（前次 ❌，已修好） | ✅ |

### 不符合與疑點
- 前次兩個 ❌（2-2.c、2-4）都已修好，其餘沒有回歸。
- 該 CI run 的整體結論是 failure，原因是 `scripts-e2e` 失敗；build-test、lint、fmt、deps、windows-build、release-bin 都是 success。條件 1 只涉及 cargo，所以腳本改為只看 build-test。出版報告寫 scripts-e2e「in_progress」，現已結束為失敗，請 lead 留意。
- 腳本在假 HOME 下沒有 gh 認證，#1 輸出 SKIP；CI 證據由 qa 在腳本外用 gh 查得。

QA 實測：PASS（待 PM 判定）

## PM 判定（2026-12-22，v0.9.0-rc.5 1618e19a8）
- 核對結果：只判最後一段「重驗（v0.9.0-rc.5）」。#1、2-1～2-4 全 ✅，前次 ❌ 2-2.c（BOM）與 2-4（`\r\n`）都已修好；Redo 修正在部署版內（lead 以 `deploy_contains.py` 核對為 DEPLOY-IN）。
- CI run 51072804720 只有 `scripts-e2e` 失敗，build-test 為 success；條件 1 只涉及 cargo，不受影響。`scripts-e2e` 由 lead 處理。

ACCEPTANCE PASS
