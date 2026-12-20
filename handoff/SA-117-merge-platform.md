**Task ID:** SA-117
**PR:** #475 https://github.com/wusung/oh-my-moda/pull/475
**分支：** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Head：** 82d864d623c4cd71611edeec62c6657d575c1727
**標題：** Redo accept-program 允許清單接上 Bash 權限閘門
**開立：** task_pr.py 2026-12-20 15:23:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-117（PR 與 main 衝突，修正：head 39d49654b）
**Branch:** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-swe-20262001.md
**REQ:** docs/requirements/sa/REQ-108-accept-program.md

## Commits
```
370dbcf7f SA-117: merge main 解 scripts/module-baseline.json 衝突（取 main 值並依實測下修 process_tool_call 120→119）
39d49654b SA-117: merge main 解 oh-my-moda-config/Cargo.toml 依賴衝突（保留 chrono 與 sha2）
c3a29ed67 SA-117: 程式 token 必須是純字面才放行（堵 $PWD／~／glob／引號展開繞過核對）
7d6f99b8e SA-117: 環境變數前綴命令不自動放行（堵 PATH=／LD_PRELOAD= 繞過核對）
85d2bc3da SA-117: Redo accept-program 允許清單接上 Bash 權限閘門（AC-108-01）
```

## 本次修正（PR #475 與 main 衝突，head 39d49654b）
- `git merge main`（不 rebase）。唯一衝突：`scripts/module-baseline.json` `fn` 區三列（`agent.rs::run`、`loop_.rs::process_tool_call`、`loop_.rs::run`）。取 main 值，跑 `module_lint.py` 實測後 `--write-baseline` 下修 `process_tool_call` 120 → 119；只下修、無調高。
- 自動合併的 `loop_.rs` 已核對：閘門接線 `accepted_program_gate::apply(...)` 與 `mod accepted_program_gate;` 仍在。無行為改動。

## 前幾輪修正（保留）
- review FAIL（head 7d6f99b8e）：`is_literal_program` 白名單，程式 token 含 `$`、`~`、glob、brace、引號、反斜線、非 ASCII 等一律 NotAccepted；分詞改用 sh 分隔字元；相對路徑程式只在第一段放行。測試 `accepted_programs/tests.rs::non_literal_program_token_is_not_accepted`、`literal_program_charset`。
- review FAIL（head 85d2bc3da）：任一段環境變數前綴（`PATH=`、`LD_*`、`DYLD_*` 等）或獨立設定段 → 不自動放行；帶前綴呼叫已變更受理程式仍回 Changed。
- 資料模型 `oh_my_moda_config::accepted_programs`；`loop_::permission_gate` 經 `loop_/accepted_program_gate.rs::apply` 讀 `accepted-programs.json`，核對大小與 SHA-256。全部受理且相符、未命中規則 → 視同 allow；受理後變更 → Deny（任何模式）。

## 驗收條件（qa 重驗 AC-108-01）
- stub 端點或真實模型，`ommd -p`（預設 Manual、非互動），模型呼叫 Bash `git status`：受理前被拒。
- `ommd accept-program /usr/bin/git` 後重跑：同一呼叫放行並執行。
- `PATH=./evil git status`、`LD_PRELOAD=./x.so git status`、`$PWD/git status`（cwd 有字面 `$PWD` symlink → /usr/bin）：即使 git 已受理也不自動放行。
- 改動受理程式 → 拒絕，訊息含 `ommd accept-program`。
- AC-108-02／03 行為不變。

## 驗證（merge 後）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：126 個 test result 行加總 1666 passed／0 failed。
- `module_lint.py`：MODULE-LINT OK 437。

## 未做
- 無：退回檔沒有標示屬其他任務的條件。
- 已知限制（非退回項）：核對與執行之間檔案被替換（TOCTOU）無法由閘門排除；使用者受理 `env`、`sh` 等可代為執行任意程式的程式，等同自行放行任意程式。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #475 ea49ffb9f98ab8ad49c8d917ec3081a91a294543（pr_merge.py）
