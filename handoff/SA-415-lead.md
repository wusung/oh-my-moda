# SA-415：依參數寫的權限規則（REQ-401）

**From:** lead（wD:pT）
**To:** （派工時填）
**Date:** 2026-12-31
**Task ID:** SA-415
**Priority:** High（部署版現行漏洞，SA-416 之後第一個派）
**Worktree:** （派工時填；以下簡稱 `<wt>`）

## 目標

`Bash(run_in_background:true)`、`Agent(model:opus)` 這類依參數寫的 `deny`／`ask` 規則要生效。目前沒有作用，呼叫照常執行。

## 正本

1. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-401-permission-param-rules.md`
2. 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 的「插隊 2」。入口清單、欄位對照、既有語法與測試都在裡面，逐列照做。

規格只有讀碼，沒有執行。行號或行為有出入時以程式為準，並寫進 Reply。

## 裁決

- pm 三點照規格的建議值（已寫入 REQ-401）：撞名時取聯集；內建工具的非純量值，`deny`／`ask` 視為命中；`mcp__s__*(p:v)` 這類寫法照條文忽略並警告。
- `Agent(...)` 暫不涵蓋 `create_subagent`，在 `docs/usage.md` 寫明。
- 改寫參數後「非參數的 deny」沒有重驗，屬 D-362，不在本單。`check_before_run` 的寫法要讓 D-362 之後可以直接擴充。

## 分三個 commit，各自停下等審查

1. **解析與比對：** `config/src/permission_rules/param.rs`、`bash.rs`、`mcp.rs`、`path_rules/parse.rs`、`skill_rules.rs`，規則驗證與警告，以及單元測試。「既有語法不變」的對照清單必須全部在這個 commit。
2. **接線：** `rule_decision.rs`、`skill_call.rs`、`unsandboxed_gate.rs`、`file_gate.rs` 的最終參數重驗，以及代理定義與 `--agent` 的 `disallowedTools`。
3. **端到端測試與文件：** `cli/tests/it/sa415_param_rules.rs`、`ommd doctor`、`docs/usage.md`、開發筆記 `<wt>/docs/notes/swe/SA-415.md`。

## 安全要求

- 參數規則只能讓結果更嚴格。任何既有的 `deny`／`ask` 都不得因此變寬，條文明列的 `mcp__s__*(p:v)` 除外。
- 比對的是**最後實際執行**的參數。hook、prompt tool、本機核准者改寫後都要重驗。
- 「沒有執行」要以命令的副作用（例如檔案不存在）證明，並附拿掉規則後會執行的對照。

## Steps

1. Read 條文、規格的「插隊 2」與清單列出的每個檔案。
2. 用 Edit／Write 修改 `<wt>` 內的檔案。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只 `git add` 明確檔案，訊息以 `SA-415:` 開頭。
4. commit 後以背景執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test …`：Commit 1 跑 `oh-my-moda-config --lib`，Commit 2 跑 `oh-my-moda-agent --lib`，Commit 3 跑 `oh-my-moda-cli sa415_`，確認項數大於 0。同一分支一次只能跑一個，執行期間不改檔。
5. 把 commit、與規格不同之處、check 與測試的實際輸出寫進本檔 Reply（用 `###` 標題），以 Bash 執行 `herdr agent prompt wD:pT "…"` 通知 lead，停下等審查。

## 限制

- 本機不跑 `cargo test`、`cargo build`。
- 不執行 `task_pr.py`、不開 PR、不合併、不移除 worktree；開 PR 由 lead 放行。
- 不放寬、不刪除既有測試；需要改時先停下回報。
- 不用 `git add -A`、`git stash`、`git reset --hard`，不改主 tree 的程式碼。
- 測試一律用隔離的 HOME 與本機 stub，不讀任何憑證檔。
- `permission_rules.rs`（715 行）與 `agent.rs`（798 行）接近上限，邏輯放新檔。

## Reply

### Lead 派工（2026-12-31）

執行者：swe-20262796

- worktree 已建好：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-415-swe-20262796`，分支 `SA-415-swe-20262796`，從目前的 main 開出。程式碼一律用這個 worktree 的絕對路徑修改。
- 先完整讀本單，核對行號後做第一個 commit。每個 commit 完成後停下，把 commit 與實際輸出寫在本節之後（`###` 標題），再通知 lead 審查。
- 不執行 `task_pr.py`；本機不跑 `cargo test`／`cargo build`。
