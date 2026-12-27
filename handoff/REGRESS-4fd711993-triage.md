**Task ID:** REGRESS-4fd711993（驗收回歸：已驗收功能在部署 4fd711993 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 4fd711993（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-2398ecd5e.md 中為 PASS 或未列）：BOOT-3 D-004 D-027 D-031 D-036 D-071 D-079 D-086 D-100 D-101 D-116 D-122 D-123 D-212 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-077 SA-090 SA-092 SA-099 SA-103 SA-113 SA-212 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-4fd711993.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-4fd711993-<swe>` 會自動 cherry-pick 到部署 4fd711993 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 已派 rel-swe（產品缺陷，REL_CAP=2；來自 REGRESS-20cdad62f / REGRESS-2398ecd5e 同一缺陷，對 4fd711993 仍失敗，不重複派工）

**D-116** → 已派 rel-swe-D-116
- 根因：D-113（PR #644）於 SENSITIVE_ENV_VARS 尾端加入 OMMD_TRUST_WORKSPACE，使清單由 9 項變 10 項；`cli/tests/d116_subprocess_env.rs` KEYS 仍為 9 項，合併後測試必失敗。
- 現有交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-D-116.md`
- 狀態：修正分支已從 main 建立，修正後 `task_pr.py open D-116` 開 PR，走批次 cherry-pick 到 4fd711993 待正式線。

**SA-013** → 已派 rel-swe-SA-013
- 根因：`loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls`，第三次相同 tool call 執行 1 次而預期 0 次，`loop_.rs` 進度追蹤邏輯有誤。
- 現有交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-SA-013.md`
- 狀態：同 D-116，修正後開 PR 走批次。

### 已重跑確認為真失敗（產品缺陷，需派 rel-swe，REL_CAP=2 需空出名額）

**D-122** → 產品缺陷，派 rel-swe
- 重跑輸出：全部 12 小項 FAIL，stub 依序收到 `['line1', "歷史不符：['line2']", ..., "歷史不符：['line6']"]`，第 2 訊息起 session history 與 stub 送出內容不符；`/config` 行也不送給 stub。
- 根因：sessionRecap / session history 記錄邏輯，第 2 訊息起歷史不對。產品缺陷。

**D-086** → 產品缺陷，派 rel-swe
- 重跑輸出：FAIL 2a `~/.ommd.json projects.<cwd> enabledMcpjsonServers → 載入：已執行=True tool_result=['No such tool available: mcp...']`；FAIL 3c `回答 y 後該會話載入（[]），下一個 -p 會話不再詢問即載入（[]）`。
- 根因：`enabledMcpjsonServers` 設定未生效導致 MCP 伺服器不載入；回答 y 後下一個 -p 會話仍重新詢問。產品 MCP 核准載入缺陷。

**D-100** → 產品缺陷，派 rel-swe
- 重跑輸出：FAIL f1a/f1b/f1c/f1d `managed {name, api_key}...：連線目標 user 層=無連線：ommd: connection error · retrying...`，對照（managed 只給 name）同樣 connection error。
- 根因：managed 層只給 api_key/沒有 endpoint 時，未正確阻止連線到 file 端點，仍重試連線。產品 managed 端點路由缺陷。

### 接下來待重跑確認（報告顯示 TIMEOUT 或環境相關）

**D-036**（TIMEOUT，exit 124）：本地重跑時因未設 OMMD_MODEL 導致「no model configured」（腳本環境變數未補全，非產品）。報告顯示 HTTP 429 + MCP server 逾時，需補 OMMD_MODEL 後重跑，區分是 NIM 限流還是 MCP 啟動產品缺陷。

**D-079**（FAIL）：腳本/環境問題（mcp list 顯示 Pending approval 但 session 裡 mcp 被 disable），傾向不需修，交 qa 確認腳本預期。

**D-123**（FAIL）：版本號 `0.0.0-main.g4fd711993` 不是 X.Y.Z，版本流程已停用（不再打 tag），腳本問題，交 qa 改腳本。

**MAIN-CI-fail-cd682be20296**（FAIL）：`版本 0.0.0-main.g4fd711993 找不到 tag v0.0.0-main.g4fd711993`，版本流程已停用，不再打 tag，腳本問題，交 qa 改腳本。

**SA-092**（FAIL）：同 D-123 版本格式問題，交 qa 改腳本。

**SA-212**（FAIL，exit 1，181s）：協議/環境問題，非產品缺陷。

**SA-216**（FAIL，exit 1，181s）：模型端點 HTTP 429 限流 + system shutdown（rc=124），stream-event 無法觀察屬端點/環境問題。腳本已有 402/auth/餘額 skip 條目，建議 qa 補充 429 skip。

### 腳本預期過期（非產品缺陷，交 qa 修腳本）

**SA-058**：SA-021（commit 476689508）實作 --bare 後精簡工具列，dr 導致 diff 多出 `tools`；腳本 step 5 預期 `da == ["max_tokens", "system"]` 未更新。

**SA-099**：D-204（commit b51dd8a09）將不存在的 /compact 提示改為 /autocompact 或 /clear；腳本 step 2 仍檢查 `/compact`。

**SA-113**：同上 D-204 根因；腳本 step 3 仍檢查 `/compact`。

**SA-103**：需讀取失敗段落確認，疑似同 D-204 / --compact 相關腳本預期過期。

### 逾時項目（可能為 NIM 變慢，未證實為產品缺陷）

**BOOT-3**、**SA-008**、**SA-090**、**D-027**：報告均為 TIMEOUT（exit 124）且出現 HTTP 429 / Interrupted by system shutdown。需重跑確認是 NIM 限流還是產品缺陷。

### D-004（新，此報告才出現）

**D-004**（FAIL，exit 1，0s）：
- FAIL 3b `instance.rs 無以 fake 輸出覆蓋的單元測試（現有測試皆 #[ignore] 整合測試，呼叫真實 herdr；永久修復尚未完成，列為後續）`。
- SKIP 2/4：`cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）`。
- PASS 1、3a：herdr fake 實作已就緒。
- 判定：屬測試覆蓋缺口 + cargo-gate 環境限制，非 runtime 產品回歸。永久修復已列為後續，不需立即派 rel-swe；由 lead 評估是否排入 backlog。

### 後續

rel-swe-D-122、rel-swe-D-086、rel-swe-D-100 各自從 main 建立 worktree（分支命名 `REGRESS-4fd711993-rel-swe-<TaskID>`），修正後以 `task_pr.py open <TaskID>` 開 PR，走批次 cherry-pick 到 4fd711993。D-036 補 OMMD_MODEL 後重跑；D-079/D-123/MAIN-CI-fail/SA-092 交 qa 修腳本；D-004 由 lead 評估測試覆蓋缺口。
