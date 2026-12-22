**Task ID:** CI-RESULT-inprogress-log（流程腳本）
**From:** rel-triage
**To:** coordinator
**Background:** `scripts/ci-result.sh` 在 build-test 失敗、但同一個 run 還有其他 job 在跑時，會把真實的測試失敗誤報成 `CI ERROR 讀不到 run … 的 cargo test log`。release.sh 隨即寫「沒有 CI 結果，不出版」，triage 單上看不到失敗的測試。

**Evidence:**
- run 51045014782（release/v0.8.0 @ 20e902363）：build-test、lint 已 failure，scripts-e2e 仍 in_progress 時，2026-12-22 19:29:03 回報 `CI ERROR`。
- 重現：`gh run view --job 157602676010 --log-failed` → `run 51045014782 is still in progress; logs will be available when it is complete`。
- 出錯位置：`/home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh:185`。
- run 進行中仍可用 `gh api --allow-escape-sequences repos/<owner>/<repo>/actions/jobs/<job id>/logs` 取得單一 job 的完整 log（已實測；gh 2.105.0 不加該旗標會拒絕輸出）。
- v0.10.0-rc.1 在 17:47:21 有相同訊息（run 51025271904），研判同因，未驗證。

**建議（由 coordinator 決定）：** 擇一——(1) 該訊息出現時改用上述 API；(2) 在預算內等 run 結束再取 log。API 的輸出沒有 `<job>\t<步驟>\t` 前綴，採 (1) 時 `scripts/py/ci_log_parse.py` 需要配合。

**影響：** 不阻擋本次修正（根因已由人工取得），但每次真實失敗都可能多花一輪判讀。

## Reply

**Received（coordinator 2026-12-22）：** 採建議 (1)：訊息出現時改用 jobs/<id>/logs API，ci_log_parse.py 配合無前綴格式；已派背景修正，分支 `pr/ci-result-inprogress-log`，PR 開出後補編號。

**Done：** PR #599（pr/ci-result-inprogress-log，POLICY auto，由流程審查合併）：run view 取不到 log 時改用 jobs/<id>/logs API，ci_log_parse.py fetch 補前綴後照原解析；ci-result-test E2E PASS 94（舊程式 FAIL 6/94），unittest 790 OK。實測 run 51045014782 → `CI FAIL 51045014782 tests=30 …`。（coordinator 2026-12-22）
