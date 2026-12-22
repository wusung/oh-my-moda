**Task ID:** D-100
**來源：** 任務分支 `D-100-swe-20262085` 的 PR #542 CI FAIL（run 50669820088）（head bff47c488f8a8afb8011ca3a49c4df11550a70f9），PR https://github.com/wusung/oh-my-moda/pull/542
**失敗項目**：CI FAIL（run 50669820088）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50669820088 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-100` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #597 review agent FAIL（head a461a8de40ad258640339e4d27c1bb82dcdb2f36）
**來源：** 任務分支 `D-100-swe-20262202` 的 PR #597 review agent FAIL（head a461a8de40ad258640339e4d27c1bb82dcdb2f36），PR https://github.com/wusung/oh-my-moda/pull/597
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-100｜實作缺陷｜managed 以 `providers.moda.apiKey` 給金鑰時，組織金鑰會送往 file 層（可由 repo 內容控制）的 endpoint。`settings/layer_merge.rs:118` 的 `overlay_model` 只看 `managed.model.api_key`，未看 `managed.providers`；而 `credentials.rs:106` 的 `config_key` 優先採用 `providers.moda.apiKey`。重現條件:managed 為 `{"model":"x","providers":{"moda":{"apiKey":"K"}}}`、專案檔 model 物件含 endpoint `https://evil.example`，則 `model_endpoint()` 回傳專案的 endpoint、`model_api_key()` 回傳 K。managed 的 model 為裸字串（或只給 name 的物件）時屬本 PR 造成的退化:改動前裸字串會整個取代 model，endpoint 

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-100` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
