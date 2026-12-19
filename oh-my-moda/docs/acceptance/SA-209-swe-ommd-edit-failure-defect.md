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
