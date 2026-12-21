**Task ID:** SA-258
**來源：** 任務分支 `SA-258-swe-20262135` 的 PR #565 CI FAIL（run 50715782102）（head db508f3bd54e12504c2407722ca431c9f557526f），PR https://github.com/wusung/oh-my-moda/pull/565
**失敗項目**：CI FAIL（run 50715782102）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50715782102 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-258` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #565 review agent FAIL（head 2d7eecce1239d4361356be9c57d6661e521f59e2）
**來源：** 任務分支 `SA-258-swe-20262135` 的 PR #565 review agent FAIL（head 2d7eecce1239d4361356be9c57d6661e521f59e2），PR https://github.com/wusung/oh-my-moda/pull/565
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-258｜實作缺陷｜`/device/token` 權杖交換請求 body 與同檔 IdP 端點契約互相矛盾:註解約定 `{"device_code","clientId":"ommd"}`（RFC 8628 風格），實作卻發送 `{"deviceCode": ..., "clientId":"ommd"}`，並且缺 RFC 8628 必要的 `grant_type`；對真實 IdP 會導致權杖交換失敗，AC-252-01 無法通過黑箱驗證。新增的 mock IdP 單元測試不斷 request body，未覆蓋此缺陷（AC-252-02「不需 apiKeyHelper」已滿足，其餘配線與 REQ-252/FR-252-01／02／03 相符）。建議將 body 改為 `{"device_code":..., "clientId":"ommd", "grant_type":"urn:ietf:params:oauth:grant-type:device_code"}`，並補上 request body 斷言後重送複審。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-258` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
