**Task ID:** D-094
**來源：** 任務分支 `D-094-swe-20262116` 的 PR #558 review agent FAIL（head 7684ea98ee474e162b6a03d077184ba3ca40ff10），PR https://github.com/wusung/oh-my-moda/pull/558
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-094｜實作缺陷｜serverUrl `*` 萬用字元不符合 AC-115-07／FR-115-10:`url_matches` 的 scheme 用 `eq_ignore_ascii_case` 做精確比對，`*://staging.example.com:*/*` 永遠不會命中任何實際 scheme；port 段的 `*` 被 `split_url` 併入 host（非純數字），`host:*` 的 host glob 與實際主機名不匹配，「host 含 `*` 時比對所有 port」失效。AC-115-07 第三例（`*://staging.example.com:*/*` 下的兩台 staging server 皆應隱藏）不通過。
> D-094｜實作缺陷｜FR-115-12／AC-115-09 規定 `${VAR}`／`${VAR:-default}` 要在「政策項目與 server 設定值兩邊」展開，但 `hidden_reason` 與 `url_matches` 僅展開政策項目（pattern），server 的實際 url/command（候選值）不展開；policy `["${HOME}/bin/server"]` 不會隱藏 `.mcp.json` 中寫 `["${HOME}/bin/server"]` 的 stdio server，違反 AC-115-09 第一例。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-094` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
