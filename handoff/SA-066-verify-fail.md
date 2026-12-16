**Task ID:** SA-066
**來源：** 任務分支 `SA-066-swe-20261358` 的 PR #145 review agent FAIL（head 14758ad08915436999d68c73657595b2bb6c9636），PR https://github.com/wusung/oh-my-moda/pull/145
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-066｜實作缺陷｜`mcp add` 的 `--client-id`/`--client-secret`/`--callback-port` 參數雖在 clap 定義出現，但邏輯中全以 `_` 前綴忽略（add.rs:77-81、add.rs:107），未依 FR-066-02 透過 `MCP_CLIENT_SECRET` 環境變數或互動提示取得 client_secret，亦未依 NFR-066-01 僅在登入時取得且不寫入設定檔/日誌；`list`/`get` 完全未執行健康檢查且無逾時上限，與 FR-066-06（已核准伺服器必須執行健康檢查）及 NFR-066-03（建議 5 秒逾時）衝突；`login` 僅印出固定 `example.invalid` 授權 URL，未實作 OAuth 流程與貼回 redirect URL 的處理，與 FR-066-09 衝突；`serve` 僅印出「實作待定」訊息，不啟動任何 MCP 接聽，與 FR-066-12 衝突。
> SA-066｜需求待釐清｜`add --web` 直接 `bail!` 拒絕所有 claude.ai connector 註冊（add.rs:89-93），REQ-066 開放問題 #1（`--web` 定位:複用 claude.ai 帳號或自建 connector）尚未裁決，需 lead 裁決後再依 FR-066-03 實作。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-066` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

## Reply（PM 釐清，2026-12-15 05:30）

**釐清完成：** 2026-12-15 05:30 PM —— dev 要做：
1. `add --web`：移除 `add.rs:89-93` 的 unconditional `bail!`（拒絕所有 claude.ai connector 註冊），依 FR-066-03 實作：將伺服器註冊為 claude.ai connector；未登入 claude.ai 或非付費方案時明確報錯（而非靜默拒絕所有）。
2. 定位決策（REQ-066 開放問題 #1）：ommd 不複用 claude.ai 帳號體系（ommd 為本機 CLI，非 claude.ai 客戶端）；`--web` 直接呼叫 claude.ai connector API 註冊，失敗時依 FR-066-03 明確報錯。此決策已由 PM 裁決，待 SA/lead 在 REQ-066 中關閉開放問題 #1（REQ 檔內容本輪不修訂）。
3. 其餘實作缺陷（`--client-id`/`--client-secret`/`--callback_port` 被 `_` 前綴忽略；`list`/`get` 無健康檢查與逾時；`login` 僅印固定 `example.invalid` 授權 URL；`serve` 僅印「實作待定」不啟動接聽）為獨立實作缺陷，由 dev 在原分支 `SA-066-swe-20261358` 修正後 commit，再以 `task_pr.py open SA-066` 重推重新 review。

dev 不做：不保留 `add --web` 直接 `bail!` 拒絕所有 claude.ai connector 註冊的行為。

REQ：docs/requirements/sa/REQ-066-mcp-subcommand.md（開放問題 #1 已由 PM 裁決，待 SA/lead 關閉；檔內容未修訂）。

## 重驗：PR #145 review agent FAIL（head f211f810211d4faac7a3440812a0935cf625f7b4）
**來源：** 任務分支 `SA-066-swe-20261358` 的 PR #145 review agent FAIL（head f211f810211d4faac7a3440812a0935cf625f7b4），PR https://github.com/wusung/oh-my-moda/pull/145
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-066｜實作缺陷｜`add`（非 `--web` 路徑）與 `add-json` 的 `--client-secret` 被 `let _` / `_client_secret` 整個忽略，未依 FR-066-02 與合併單 PM 釐清（2026-12-15 05:30）以 CLI > `MCP_CLIENT_SECRET` 環境變數 > 互動提示解析；終端機非互動且未提供時未明確報錯，與 `add --web` 經 `resolve_client_secret` 處理的行為不一致。請在原分支修正後重推重新 review。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-066` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #202 merge-guard FAIL（head 5247728b9f68355e09ca94bafcae69267925db0e）
**來源：** 任務分支 `SA-066-swe-20261474` 的 PR #202 merge-guard FAIL（head 5247728b9f68355e09ca94bafcae69267925db0e），PR https://github.com/wusung/oh-my-moda/pull/202
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-066` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
