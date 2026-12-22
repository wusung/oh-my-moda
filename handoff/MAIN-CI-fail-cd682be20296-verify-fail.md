**Task ID:** MAIN-CI-fail-cd682be20296
**來源：** lead（2026-12-20）：SA-261 PR #446 合入 main（cd682be20296）後 main CI `deps` job 由 success（e6adaedb9e）轉 failure：`cargo deny check licenses` FAILED——(1) `borrow-or-share` 授權 MIT-0 不在白名單；(2) 工作區 crate `oh-my-moda-mcp`（D-036 新增）沒有 license 欄位，deny.toml 也沒有對應 clarify。
**退回原因：** main CI 失敗（deps／licenses）

**lead 裁決（修法）：**
1. /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/deny.toml 的 `[licenses] allow` 加 `"MIT-0",`（MIT 去掉署名要求的寬鬆授權，OSI 核准，與本專案 MIT 散布相容），行尾註明來源 crate（borrow-or-share，jsonschema 相依）。
2. 同檔比照既有 clarify 區塊新增 `[[licenses.clarify]] crate = "oh-my-moda-mcp" expression = "MIT" license-files = []`，依字母序放在 oh-my-moda-hooks 與 oh-my-moda-model 之間。
3. 順手核對：`cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name'` 列出的每個工作區 crate 都有 clarify（或 license 欄位），缺的一併補。
4. 不在範圍：jsonschema resolve-http 不經 TLS 政策——由 D-045（swe-20261915，PR 已開）處理；若 D-045 關閉 resolve-http 後 borrow-or-share 不再被引入，MIT-0 白名單仍保留無害。

**建議修正點：** 在修正 worktree 改 deny.toml（Edit），跑 `cargo deny check licenses`（若本機無 cargo-deny 則 `cargo install cargo-deny --locked` 後跑）與 `cargo deny check bans advisories` 確認無新錯；commit 訊息以 `MAIN-CI-fail-cd682be20296:` 開頭；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-cd682be20296` 開 PR。不要 rebase／force，不直接執行 gh。

**分類：** 實作缺陷（CI 設定）

## 重驗：PR #460 merge-guard FAIL（head aa4174873369138d319714a6f86c182827372acd）
**來源：** 任務分支 `MAIN-CI-fail-cd682be20296-swe-20261923` 的 PR #460 merge-guard FAIL（head aa4174873369138d319714a6f86c182827372acd），PR https://github.com/wusung/oh-my-moda/pull/460
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-cd682be20296` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
