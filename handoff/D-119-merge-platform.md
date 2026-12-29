**Task ID:** D-119
**PR:** #956 https://github.com/wusung/oh-my-moda/pull/956
**分支：** D-119-swe-20262578
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578
**Head：** 2cb66f83b9253601b5fbdc8ad86127cb655714f9
**標題：** 自動分類器加入近期對話脈絡與 autoMode 規則，稽核行僅寫 debug log
**開立：** task_pr.py 2026-12-29 10:03:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-119
分支: D-119-swe-20262578
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-20262578
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-119-swe-20262578.md

## git log --oneline main..HEAD

```
2cb66f83b D-119: docs/usage.md D-119 節移至 repo 根目錄並標註 v0.12.0
47a6d5b9e D-119 segment 2 follow-up: secret test with control + usage.md v0.12.0 heading
759f8e8e7 D-119 segment 2: classifier prompt escapes <, redact tests, d119 integration tests
94557f8c7 D-119: 修正 module_lint、3 個測試、句點與 tempdir（segment 1 收尾）
772378a63 D-119: 修正 prompt 換行/引號、截斷方向、redact 還原與分類器專用函式
58e27d2fb Merge branch 'main' into D-119-swe-20262578
3d85eee36 D-119: auto mode 分類器 prompt 加入近期對話脈絡與 autoMode 規則；稽核行只走 debug sink
299d9161f D-119: auto mode 分類器 prompt 加入近期對話脈絡與 autoMode 規則；稽核行只走 debug sink
```

## 改了哪些檔與原因（與 D-119 直接相關）

核心實作：
- `oh-my-moda/crates/oh-my-moda-agent/src/classifier/prompt.rs`：prompt 加入近期對話脈絡（最近 5 則使用者訊息、由新到舊累加、超過上限捨棄較舊、單一訊息過長保留開頭並加截斷標示）與生效的 autoMode 四類規則（environment/hard_deny/soft_deny/allow，各占一行並附固定說明，hard_deny 優先於 allow）；不送出未展開的 `$defaults`；脈絡以 JSON 字串輸出並將 `<` 轉義為 `\u003c`（含 `<arguments>` 區塊）；遮罩後再截斷。
- `oh-my-moda/crates/oh-my-moda-agent/src/api_error/redact.rs`：`redact` 還原為原本行僅（不再改壞一般錯誤訊息如 "password is incorrect"）；另加 `redact_for_classifier`（先呼叫 `redact`，再套用 `KEY_IS_VALUE`），只給分類器使用，遮罩 `Authorization: Bearer`、`OPENAI_API_KEY=`、`"github_token":`、`sk-`/`ghp_` 等格式與 `https://user:pass@host`。
- `oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs`：稽核行只走 debug sink，沒有 sink 時不輸出到 stdout/stderr；分類器失敗仍為拒絕（fail-closed）。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` + `loop_/tests/recent_context.rs`（新檔）：`recent_user_context()` 取最近 5 則 `HistoryEntry::User`，依時間順序，保留最新；排除工具結果與助手文字。

測試：
- `oh-my-moda/crates/oh-my-moda-agent/src/classifier/prompt/tests.rs`：每種秘密寫法各一例、值不出現在 prompt；`</recent_conversation>` 跳脫只出現一次；規則各占一行斷言；prompt 不含字面 `\n`。
- `oh-my-moda/crates/oh-my-moda-agent/src/api_error/redact/tests.rs`：`redact("password is incorrect")` 不變；`redact_for_classifier("password is hunter2")` 會遮罩。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tests/recent_context.rs`（新檔）：紀錄 7 則使用者訊息夾雜助手文字與工具結果，只回傳第 3～7 則；最近訊息超過上限時保留最新、捨棄較舊。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d119_classifier_context.rs`（新檔，已在 `tests/it/main.rs` 字母序登記）：分類器請求含使用者最近一則訊息與自訂 soft_deny 規則文字，不含 `$defaults`；假機密不出現（並加控制組斷言同一則訊息確實在請求中，只有機密被遮罩）；未開 debug 時 stdout/stderr 都沒有 `classifier_request_`，`--debug-file` 時檔案有這些行（對照組）；分類器失敗→工具未執行、使用者看到失敗訊息；hard_deny 與 allow 同時設定→兩類文字與優先順序說明都在請求中。

文件：
- `docs/usage.md`（repo 根目錄）：「auto mode 分類器參考最近對話與規則（D-119，v0.12.0 起）」一節：分類器參考最近使用者訊息與 autoMode 規則；`classifier_request_*` 只寫入 debug log（`--debug-file`）；分類器失敗為拒絕。
- `oh-my-moda/docs/usage.md`：移除誤放的 D-119 說明段落（應寫在根目錄檔）。
- `docs/notes/swe/D-119.md`：做法與測試結果筆記。
- `scripts/module-baseline.json`：module_lint 基準下修（1167→1196），未調高。

註：分支已 `git merge main`（本機 main），PR 以 origin/main 為基準；main..HEAD 含主樹上其他任務的合併內容，非本次 D-119 獨有。

## 驗收條件（stub，每項皆有 GitHub 測試為證）

1. 分類器請求內含使用者最近一則訊息與自訂 soft_deny 規則文字；不含未展開的 `$defaults`。✅ d119_（5 passed）
2. 假機密不出現在分類器請求中；並加控制組斷言同一則訊息確實在請求中，只有機密被遮罩。✅ d119_
3. 未開 debug：stdout、stderr 都沒有 `classifier_request_`；開 `--debug-file` 時寫入該檔（對照組）。✅ d119_
4. 分類器失敗仍為拒絕（fail-closed），工具未執行，使用者看到失敗訊息。✅ d119_
5. hard_deny 與 allow 同時設定：兩類自訂規則文字與優先順序說明都在請求中。✅ d119_

## GitHub 測試結果（quick_test.py，一次一組，QUICK PASS）

| 測試組 | run 編號 | 結果 |
|---|---|---|
| `oh-my-moda-agent --lib classifier` | 52426837614 | 60 passed |
| `oh-my-moda-agent --lib api_error` | 52427657353 | 10 passed |
| `oh-my-moda-agent --lib loop_` | 52428465094 | 84 passed |
| `oh-my-moda-cli d119_` | 52428834788 | 5 passed |
| `oh-my-moda-cli d105_` | 52429354851 | 9 passed |

`python3 -I scripts/py/module_lint.py` OK（1196，未調高基準）；`quick_test.py check` 通過。無 `SKIPPED`。`cargo check`/`cargo test` 未在本機跑（整個 workspace 之測試由 CI 跑）。

**純文件：** 否（含 Rust 實作與測試）。
**大量刪除：** 否（crates/ 無淨刪超過 150 行；diff 統計中的大量刪除來自 `git merge main` 帶入的其他任務清理，非本次 D-119 刪除）。
