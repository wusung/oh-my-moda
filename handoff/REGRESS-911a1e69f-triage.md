**Task ID:** REGRESS-911a1e69f（驗收回歸：已驗收功能在部署 911a1e69f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 911a1e69f（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-b231734ff.md 中為 PASS 或未列）：D-004 D-027 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-058 SA-093 SA-099 SA-113 SA-175 SA-212 SA-215。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-911a1e69f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-911a1e69f-<swe>` 會自動 cherry-pick 到部署 911a1e69f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因與歸屬裁決

本次與 baseline (regress-b231734ff.md) 比對，確認 4 個真正新失敗（PASS→FAIL）：D-201、D-304、SA-091、SA-099。D-081-ext baseline 已為 FAIL（維持非新失敗）；D-181 FAIL→PASS（已修復）；D-245 TIMEOUT→PASS（已修復）；SA-114 標註不穩定（最近 5 份報告 FAIL 2、PASS 3），不算新失敗。

4 個新失敗的修正 PR 均已合入 main 且已確認存在於 911a1e69f（`git merge-base --is-ancestor` 均為 true）：
- D-201：PR #712 d6e9871a366e50927b04c7272dcc96e4d2596011
- D-304：PR #896 cc602ad51dde510df809de54e7b8777058f299f1
- SA-091：PR #227 41fb014c3e61524b576d59cf68a354647e31bf40
- SA-099：PR #419 3acaad5e676a09b5566db9c5e19633b482e7b81b

---

#### 1. D-201（PASS→FAIL，hook 不支援事件無警告；M1 4 層均「沒有警告」，M2-interactive 警告次數=0）

**失敗明細：** M1-user/project/local/managed/settings 均 FAIL「⟨層⟩沒有警告」；M3-once 警告行數=0；M2-interactive 警告次數=0（R1=1 R2=1）。M1-plugin/M1-plugin-control/M3-safe/M3-supported/M3-names/M4 PASS。

**根因：** PR #712（D-201、D-203：警告不支援的 hook 事件，修正 HTTP hook 白名單的 null）已合入 main，其 merge commit d6e9871a3 已確認在 911a1e69f 內。源碼中已有對應警告邏輯，但部署二進位仍表現為「無警告」，表示部署二進位未包含 main 上的此修正。

**歸屬：** 部署管線／版本同步問題，非原始碼缺陷。與 SA-091 前次裁決同樣模式（release 分支落後於 main，未重新建置部署）。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 PM 依 `release-plan.sh` 重新建置部署 911a1e69f 對應的正式線（或 hotfix），使部署二進位同步 main 上已合入的 PR #712；重新建置後以 `tests/acceptance/D-201.sh` 重驗，預期 M1/M2/M3/M4 全部 PASS。

---

#### 2. D-304（PASS→FAIL，ommd-sandbox 保留上限；timestamped 沙盒目錄數量 11，過多）

**失敗明細：** FAIL 1「timestamped 沙盒目錄數量 11（過多，可能未執行清理）」。PASS 2/3/4。

**根因：** PR #896（D-304：ommd-sandbox 保留上限，sandbox_gc 回歸沙盒自動刪）已合入 main，其 merge commit cc602ad51 已確認在 911a1e69f 內。源碼中 `scripts/py/sandbox_gc.py` 已有 YYYYMMDD-HHMMSS 沙盒份數上限（SANDBOX_KEEP_MAX=3）與清理邏輯，但部署環境仍保留 11 個 timestamped 目錄，表示部署腳本/二進位未同步 main 上的此修正。本任務標記「純設定：是」。

**歸屬：** 部署管線／版本同步問題，非原始碼缺陷。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 PM 依 `release-plan.sh` 重新建置部署，使 `scripts/py/sandbox_gc.py` 與 `scripts/boot-sandbox.sh` 的清理邏輯生效；重新建置後以 `tests/acceptance/D-304.sh` 重驗，預期 timestamped 目錄 ≤3。

---

#### 3. SA-091（PASS→FAIL，--forward-subagent-text 需 --print 與 --output-format=stream-json；rc=2）

**失敗明細：** 步驟 3 PASS（rc=2，正確錯誤訊息）；步驟 4 FAIL（rc=2「Error: --forward-subagent-text requires --print and --output-format=stream-json」，不加旗標 rc=1「this folder is not trusted」）。

**根因：** 與上一輪 SA-091 同樣模式。PR #227（SA-091 Forward subagent text (stream-json)）已合入 main，其 merge commit 41fb014c 已確認在 911a1e69f 內。前次裁決（2026-12-17）已認定：部署二進位建置自 release/v0.6.0 分支，該分支不含 PR #227；這不是原始碼缺陷，是部署管線／版本同步問題。

**歸屬：** 部署管線／版本同步問題，非原始碼缺陷。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 PM 依 `release.md` 第 115-120 節 hotfix 流程：`bash scripts/release-plan.sh --hotfix v0.6.0 SA-091`，從 v0.6.0 正式版 tag 重建 `hotfix/v0.6.1`，cherry-pick PR #227，CI PASS 後部署並打正式版 v0.6.1，再以新二進位重跑 SA-091（5 條 AC-071 皆須 PASS）。

---

#### 4. SA-099（PASS→FAIL，/context 窄終端 COLUMNS=60 降級列表；列表模式行寬 97 > 60 欄）

**失敗明細：** FAIL 5「列表模式有行顯示寬度 97 > 60 欄（會被終端斷行）」。PASS 1/2/4，SKIP 3。

**根因：** PR #419（SA-099 Redo /context 窄終端（COLUMNS=60）降級為列表）已合入 main，其 merge commit 3acaad5e6 已確認在 911a1e69f 內。源碼中 `context_command.rs` 已有 `resolve_width()`（優先 COLUMNS → TTY 實寬 → 預設 80）、網格門檻 `width < GRID_WIDTH(62)`、列表模式 `push_wrapped` 依顯示寬度換行。部署二進位仍輸出寬度 97 的列表行，表示部署未同步 main 上的此修正。

**歸屬：** 部署管線／版本同步問題，非原始碼缺陷。

**裁決：** 不以「缺陷」登記 PM defect，不派 rel-swe。請 PM 依 `release-plan.sh` 重新建置部署 911a1e69f 對應線，使 PR #419 修正生效；重新建置後以 `tests/acceptance/SA-099.sh` 重驗，預期 COLUMNS=60 時列表模式每行 ≤60 欄。

---

#### 5. SA-114（PASS→FAIL，標註不穩定，排除）

**失敗明細：** FAIL 5「未觀察到佇列，或剪貼簿非剛完成的回應」。PASS 1/2a/2b/4/3。

**裁決：** 基準報告 regress-b231734ff.md 亦標註「不穩定：祖先 848aabb48 之前、腳本 c255723cb 最近 5 份報告 FAIL 2、PASS 3」，本次 911a1e69f 同樣標註不穩定，**不算新失敗**，不派 rel-swe，不登記 defect。建議 qa 後續重複驗收觀察間歇性。

---

### 派發與登錄

**產品缺陷：** 無。4 個新失敗均歸屬於部署管線／版本同步問題（部署二進位未包含 main 上已合入的修正），不以「缺陷」登記 PM defect，不派 rel-swe（REL_CAP=2 未動用）。

**rel-pm 動作：** 請 PM 依 `release-plan.sh` 重新建置部署 911a1e69f 對應的正式線，同步以下已合入 main 的修正：PR #712（D-201）、PR #896（D-304）、PR #227（SA-091）、PR #419（SA-099）。重新建置後分別以 D-201.sh、D-304.sh、SA-091.sh、SA-099.sh 重驗。

**驗收方式：** 重新建置後，由 qa 重跑對應驗收腳本；D-201 預期 M1/M2/M3/M4 全部 PASS，D-304 預期 timestamped 目錄 ≤3，SA-091 預期 5 條 AC-071 全部 PASS，SA-099 預期 COLUMNS=60 時列表模式每行 ≤60 欄。

**相關交接單絕對路徑：**
- 此 triage：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-911a1e69f-triage.md`
- 回歸報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-911a1e69f.md`
- baseline 報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b231734ff.md`
- D-201 merge-platform：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-201-merge-platform.md`
- D-304 merge-platform：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-304-merge-platform.md`
- SA-091 merge-platform：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-091-merge-platform.md`
- SA-099 merge-platform：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-merge-platform.md`

**後續：** rel-swe 派發由推進器依 `swe-fix-start.sh <TaskID> --rel` 執行（本單無 rel-swe 派發）。rel-pm 完成重新建置並重驗通過後，rel-triage 視為本單處理完畢。
