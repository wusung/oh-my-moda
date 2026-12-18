**Task ID:** SA-101
**來源：** 任務分支 `SA-101-swe-20261618` 的 PR #280 review agent FAIL（head 9bb84f20d63731f8984450226c174d8b7efb744e），PR https://github.com/wusung/oh-my-moda/pull/280
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-101｜實作缺陷｜`run()` 以 `let _ =` 吞掉 `save_analyzed` 與 `write_report` 的 IO 錯誤，寫入失敗時仍輸出「報告已寫入」，AC-082-01（執行後 `~/.claude/usage-data/report.html` 存在）會靜默不符；錯誤應回報使用者或令輸出反映實際結果。（歸類:錯誤被吞掉）
> SA-101｜需求待釐清｜FR-082-05／AC-082-05 要求以與一般會話相同的 provider/模型生成報告並將 token 計入同一帳戶 `/usage` 統計，實作僅為本機啟發式、不呼叫模型也未接用量統計（僅 docstring 與註解聲稱）；需確認是預期簡化尚未補齊，或是缺漏。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-101` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 20:23:37 PM —— dev 要做：(1) 修正 `run()` 以 `let _ =` 吞掉 `save_analyzed` 與 `write_report` 的 IO 錯誤，寫入失敗時不再輸出「報告已寫入」，錯誤應回報使用者或令輸出反映實際結果，確保 AC-082-01（執行後 `~/.claude/usage-data/report.html` 存在）不靜默不符；（2) 依 REQ-082（已修訂 commit 91c44942）採用方案 (b)：`/insights` 報告生成以本機啟發式執行，不發計費 API 請求，不上傳除分析請求外的任何資料（FR-082-05）；`/insights` 以本機啟發式生成報告，不發計費 API 請求，token 用量不計入 /usage 統計（AC-082-05）；NFR-082-03 移除「如模型錯誤」提及。dev 不做：不發計費 API 請求、不將 token 計入 /usage（符合已修訂 REQ）。REQ：oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md（已修訂 commit 91c44942）。
## 重驗：PR #280 review agent FAIL（head 66ef8bb3a410bf6cd3bf457c08df0dcc278bd50d）
**來源：** 任務分支 `SA-101-swe-20261618` 的 PR #280 review agent FAIL（head 66ef8bb3a410bf6cd3bf457c08df0dcc278bd50d），PR https://github.com/wusung/oh-my-moda/pull/280
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-101｜實作缺陷｜`run()` 在 `results.len()` 達到 `MAX_SESSIONS`（200）時即 `break`，導致標頭 `total` 僅累計到上限前的會話；會話總數超過 200 且上限被命中時，標頭會顯示 `200 sessions (200 total)` 而非 `200 sessions (N total, N＞200)`，不符合 AC-082-04。`total` 應統計所有非佔位、尚未分析的會話，不得受已分析數上限截斷。
> SA-101｜需求待釐清｜AC-082-05／FR-082-05（報告須以與一般會話相同的 provider／模型執行，並將 token 計入同一帳戶 `/usage` 統計）尚未實作；`insights.rs` 第 45-46 行已註明「待 PM／Lead 裁決後補齊」，屬需求決策，非本 review 可自行裁定的實作缺陷。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-101` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 20:54:18 PM —— dev 要做：(1) 修正 `run()` 在 `results.len()` 達到 `MAX_SESSIONS`（200）時即 `break`，導致標頭 `total` 僅累計到上限前的會話；`total` 應統計所有非佔位、尚未分析的會話，不得受已分析數上限截斷（會話總數超過 200 時標頭顯示 `200 sessions (N total, N＞200)`），符合 AC-082-04；（2) 依 REQ-082（已修訂 commit 91c44942）與 SA 釐清（commit ac592bf5）實作：`/insights` 報告生成以本機啟發式執行，不發計費 API 請求，不上傳除分析請求外的任何資料（FR-082-05）；`/insights` 以本機啟發式生成報告，不發計費 API 請求，token 用量不計入 /usage 統計（AC-082-05）；移除 insights.rs 第 45-46 行「待 PM／Lead 裁決後補齊」註解，NFR-082-03 移除「如模型錯誤」提及。dev 不做：不發計費 API 請求、不將 token 計入 /usage（符合已修訂 REQ）。REQ：oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md（已修訂 commit 91c44942；insights.rs 註解已移除 commit ac592bf5）。

## 重驗：PR #280 CI FAIL（run 50084942093）（head de368375bd80d7f84913c8cd3854b5c0498a6494）
**來源：** 任務分支 `SA-101-swe-20261618` 的 PR #280 CI FAIL（run 50084942093）（head de368375bd80d7f84913c8cd3854b5c0498a6494），PR https://github.com/wusung/oh-my-moda/pull/280
**失敗項目**：CI FAIL（run 50084942093）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50084942093 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-101` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #356 merge-guard FAIL（head 68b4e4aabc27a0765399628cd7823a512e775c2a）
**來源：** 任務分支 `SA-101-swe-20261774` 的 PR #356 merge-guard FAIL（head 68b4e4aabc27a0765399628cd7823a512e775c2a），PR https://github.com/wusung/oh-my-moda/pull/356
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-101` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #356 CI FAIL（run 50378625444）（head c83c58af2bec7a3220db5b1a779bda165a5c6692）
**來源：** 任務分支 `SA-101-swe-20261774` 的 PR #356 CI FAIL（run 50378625444）（head c83c58af2bec7a3220db5b1a779bda165a5c6692），PR https://github.com/wusung/oh-my-moda/pull/356
**失敗項目**：CI FAIL（run 50378625444）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50378625444 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-101` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
