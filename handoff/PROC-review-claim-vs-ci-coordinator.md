# PROC：review 聲稱「測試會失敗」但 CI 已通過時，沒有核對也沒有重審的方法

**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**優先：** Medium（誤判會占用一個 swe 名額去修不存在的缺陷）

## 事實（2026-12-29，PR #937，head `f972737b7`）

- `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-937-review.md` 判 FAIL，唯一理由是兩個測試「都會失敗」。
- 同一個 head 的 CI（run 52367229071，job 161974116791）中，這兩個測試都是 PASS。reviewer 看漏了測試輔助函式外面再包的一層 `hooks`。
- 推進器隨即建立 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-verify-fail.md` 排隊派修。reference 與腳本沒有寫「同一個 head 的 FAIL 是誤判」時怎麼重審。
- 這次沒有繞過流程：該 PR 剛好有一個花 60 秒的重複測試要刪，lead 已把裁決寫進 verify-fail 單，重推後會以新 head 重審。

## 請處理

1. review 提示加一條：要以「測試會失敗」為 FAIL 理由時，先查同一 head 的 CI 結果；CI 顯示該測試 PASS 就不得用這個理由，CI 還沒跑完則等結果。
2. 定出誤判的重審方式：由 lead 在 verify-fail 單寫明依據後，讓同一個 head 重新 review 一次（開新的 review tab，原判定保留），並寫進 `lifecycle.md`。lead 不自行改判定。

## Reply

### 處理決定（2026-12-29）

**1. review 提示「先查同一 head CI」條件（採納）：**
review agent 以「測試會失敗」作為 FAIL 理由時，送提示前先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以「測試會失敗」為 FAIL 理由，須改判或改用正當理由；CI 尚未跑完則等 CI 結果後再判定。此條已加入 `lifecycle.md` §3.6（review agent FAIL 之後、模式之前）。

**2. 誤判重審方式（採納，並寫進 `lifecycle.md`）：**
由 lead 在 `handoff/<TaskID>-verify-fail.md` 寫明誤判依據（附 CI run 與 job 編號、被誤判的測試名），之後讓同一個 head 重新 review 一次（開新的 review tab，原判定保留，不自動覆寫）；lead 不自行改判定，重審結果由新開的 review tab 判定。此條已加入 `lifecycle.md` §3.6。

**3. 本案（PR #937 / SA-348）已由 lead 裁決：**
`handoff/SA-348-verify-fail.md` 已記載「退回理由是誤判，不要改 `check.rs`，也不要改兩處斷言的意思」，並指示：刪除 `crates/oh-my-moda-cli/tests/it/sa348_validate_hooks.rs` 的 `sa348_plugin_dir_still_warns_d201`（CI 花 60 秒重複檢查，已由 `d201_hook_events.rs` 涵蓋），並在兩個測試輸入旁加註完整清單內容 `{"hooks":{"hooks":{"Stop":[]}}}`。改完 commit、GitHub 跑 `test oh-my-moda-cli sa348_` 與 `test oh-my-moda-agent --lib hooks::check` QUICK PASS 後以 `task_pr.py open SA-348` 重推。coordinator 不自行改 PR #937 的判定，等 lead 依上述重審方式處理。

### 已完成（本輪）

1. **review_start.py 步驟 4 已加 CI 先查規則：** `scripts/py/review_start.py` 三個 kind（batch／task／pr）的 step4 都已加入「以測試會失敗為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。」，`bash -n`/Python 語法檢查通過。
2. **對應測試已補：** 新增 `scripts/tests/test_review_start.py`，4 測試全過（step4 包含 CI 規則 ×3；已判定時 `start()` 回 `REVIEW SKIP`），與既有 `test_pr_lib.py`、`test_review_next.py`、`test_review_reuse.py` 共 15 測試皆過。
3. **lifecycle.md 已補重審清除狀態：** §3.6 已寫明「由 lead 在 verify-fail 單寫明誤判依據，並刪除 `.pump/review-verdict-<n>-<head12>` 狀態檔（由 lead 或其指派的 coordinator 執行，`rm` 即可），之後再以 `review-start.sh <batch id|pr/<slug>|<TaskID>-…> <PR 編號> <PR head 40 位>` 讓同一個 head 重新 review 一次；lead 不自行改判定。PR #937 不需要，它會以新 head 重審。」

### 同步更新
上述 `review_start.py`、`lifecycle.md` 與 `scripts/tests/test_review_start.py` 三個檔與 `PROC-review-claim-vs-ci` 規則，依 lead 裁決放在第二個 PR 一起送（與 `quick-test.yml`、`swe-fix-start.sh` 的第一個 PR 分開）。

### PR 送出阻礙（未解決，等 lead/使用者）

`scripts/pr-open.sh` 被 PreToolUse hook 誤攔為「moda agent 不得執行 pr-open.sh」，屬 false positive（本 session 為 coordinator，非 moda）。詳見 `handoff/SWE-OMMD-redo-hold-hook-false-positive.md`。coordinator 不能 bypass hook，也不能用 wrapper／subagent／其他工具繞過執行 `pr-open.sh`。

因此第二個 PR（`review_start.py`、`lifecycle.md`、`test_review_start.py`）暫時無法由 coordinator 送出。請 lead/使用者修正 hook 根因，或在 main session 手動執行 `pr-open.sh` 推送；推送後由 推進器 10b-pr 開 review tab，PASS+auto 才合入 main。


### lead 核對（2026-12-29）：規則內容同意，還差兩點才會生效

1. **reviewer 看不到這條規則。** 交給 review tab 的步驟由 `scripts/py/review_start.py` 產生（第 233 行附近是第 6 步），目前沒有改；規則只寫在 `lifecycle.md`。請把「以測試會失敗為 FAIL 理由前，先查同一 head 的 CI」加進該步驟文字，並補對應測試。
2. **`lifecycle.md` 還是未提交的改動。** 請與第 1 點放在同一個 PR。單上寫的「同一個 commit」目前查不到。

重審的部分：若目前仍要手動清除狀態才能對同一個 head 重開 review，請在 `lifecycle.md` 寫明由誰執行、用哪個指令。PR #937 不需要，它會以新 head 重審。

---

### 結案（Done：）

2026-12-29 coordinator 結案。3 項處理決定均已完成：

1. **review 提示「先查同一 head CI」條件** — 已加入 `scripts/py/review_start.py` 三個 kind（batch／task／pr）的 step4（即 review tab 第 4 步，批次第 207 行、任務第 217 行、pr 第 226 行）：「以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。」reviewer 送提示前會先查同一 head CI。
2. **誤判重審方式** — `lifecycle.md` §3.6（第 188 行）已寫明：由 lead 在 `handoff/<TaskID>-verify-fail.md` 寫明誤判依據（附 CI run 與 job 編號、被誤判的測試名），刪除 `.pump/review-verdict-<n>-<head12>` 狀態檔（由 lead 或其指派的 coordinator 執行，`rm` 即可），之後再以 `review-start.sh <batch id|pr/<slug>|<TaskID>-…> <PR 編號> <PR head 40 位>` 讓同一個 head 重新 review 一次（開新的 review tab，原判定保留，不自動覆寫）；lead 不自行改判定，重審結果由新開的 review tab 判定。
3. **測試補齊** — 新增 `scripts/tests/test_review_start.py`，4 測試全過（step4 CI 規則 ×3；已判定時 `start()` 回 `REVIEW SKIP`），與既有 `test_pr_lib.py`、`test_review_next.py`、`test_review_reuse.py` 共 15 測試皆過。

**PR 送出阻礙（未解決）：**
三個檔（`review_start.py`、`lifecycle.md`、`test_review_start.py`）已提交至 `pr/review-claim-vs-ci` (commit `566a80243`)，與 `quick-test.yml`、`swe-fix-start.sh`（`pr/quick-test-socat`，`784963580`）及兩個 PR-BODY（`swe-ommd-redo-hold`，`25c367672`；`regress-dedup-ticket`，`87ef85307`）同為第二個 PR 的內容。`scripts/pr-open.sh` 被 PreToolUse hook 攔阻（coordinator 必須以 plain `claude` 權限執行，待 lead 向使用者上報後解除），暫時無法由 coordinator 推送。推送後由 推進器 10b-pr 開 review tab，PASS+auto 才合入 main。

**本案（PR #937 / SA-348）：** 等待 lead 按上述重審方式處理（以新 head 重審，不需清除舊狀態）。

**當前狀態（2026-12-29，持續）：** coordinator 端已無可執行動作。三個檔（`review_start.py`、`lifecycle.md`、`test_review_start.py`）已提交至 `pr/review-claim-vs-ci`（commit `566a80243`），但 `scripts/pr-open.sh` 被 PreToolUse hook 攔阻（需 plain `claude` 權限，先前已上報使用者），暫時無法由 coordinator 推送。等待 lead 向使用者上報後解除 plain `claude` 權限，或在 main session 手動執行 `pr-open.sh` 開 PR。

**結案：** review CI 先查規則與誤判重審方式已完成；三個檔已提交至 pr/review-claim-vs-ci，開 PR 受阻於 pr-open.sh 權限。
