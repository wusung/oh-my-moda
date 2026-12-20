**Task ID:** SA-117
**PR:** #475 https://github.com/wusung/oh-my-moda/pull/475
**分支：** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Head：** 39d49654bf47b2f4edbacaa31dfc23c2d24033aa
**標題：** Redo accept-program 允許清單接上 Bash 權限閘門
**開立：** task_pr.py 2026-12-20 14:33:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-117（PR 與 main 衝突，修正：head c3a29ed67）
**Branch:** SA-117-swe-20261935
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-swe-20261991.md
**REQ:** docs/requirements/sa/REQ-108-accept-program.md

## Commits
```
39d49654b SA-117: merge main 解 oh-my-moda-config/Cargo.toml 依賴衝突（保留 chrono 與 sha2）
c3a29ed67 SA-117: 程式 token 必須是純字面才放行（堵 $PWD／~／glob／引號展開繞過核對）
7d6f99b8e SA-117: 環境變數前綴命令不自動放行（堵 PATH=／LD_PRELOAD= 繞過核對）
85d2bc3da SA-117: Redo accept-program 允許清單接上 Bash 權限閘門（AC-108-01）
```

## 本次修正（PR #475 與 main 衝突，head c3a29ed67）
- `git merge main`（不 rebase）。唯一衝突：`crates/oh-my-moda-config/Cargo.toml` `[dependencies]`，本分支加 `sha2`、main 加 `chrono` → 兩者都保留。無行為改動。
- 自動合併檔已核對：`oh-my-moda-config/src/lib.rs` 只多 `pub mod accepted_programs;`；`scripts/module-baseline.json` 保留本分支下修值。

## 前一輪修正（PR #475 review agent FAIL，head 7d6f99b8e）
| 退回原因 | 修正 |
|---|---|
| `resolve_program` 以字面路徑解析程式 token，但 `sh -c` 會先做變數／glob 展開；`$PWD/git`（repo 附字面 `$PWD` symlink → /usr/bin）被核對成已受理 git，實際執行 `cwd/git`；`$HOME/…`、`$OLDPWD/…`、`*?[` 同類 | 改用白名單：`is_literal_program` 只接受 ASCII 英數與 `/._+,:@%-`。含 `$`、`~`、`*?[]`、`{}`、引號、反斜線、括號／重導向、非 ASCII 字元的程式 token 一律 NotAccepted，且不解析 |
| 同類（本輪主動一起堵） | ① 分詞改用 `sh` 的分隔字元（空白、tab），不用 `split_whitespace`：避免 `evil/git<U+00A0>x` 被核對成 `evil/git`。② 相對路徑程式（`./x`、`dir/x`）只在第一段放行：前一段（如 `cd`）可能改變目錄 |
| 模組註解「切得越細只會更難放行」前提不成立 | 改寫模組說明：核對對象必須等於 sh 實際執行對象，故要求程式 token 為純字面 |

測試：`accepted_programs/tests.rs::non_literal_program_token_is_not_accepted`（重現退回原文的 symlink 攻擊：`$PWD`、`~`、`'evil'`、`m*`、U+00A0 名稱的 symlink 指向受理程式目錄，cwd 另放 evil 同名腳本；`$PWD/mytool`、`${PWD}/…`、`$HOME/…`、`~/…`、引號、反斜線、glob、brace、U+00A0 皆 NotAccepted；對照組 `lit/mytool` 仍 Accepted；`mytool; lit/mytool` NotAccepted；參數含 `$` 不影響）、`literal_program_charset`。

## 前一輪內容（保留）
- 資料模型與讀取在 `oh_my_moda_config::accepted_programs`；`loop_::permission_gate` 經 `loop_/accepted_program_gate.rs::apply` 讀 `accepted-programs.json`，核對大小與 SHA-256。全部受理且相符、未命中規則 → 視同 allow；受理後變更 → Deny（任何模式）。
- 不自動放行：命令替換（`$(`、反引號、`<(`、`>(`）、任一段環境變數前綴（`PATH=`、`LD_*`、`DYLD_*` 等）、任一段程式未受理、非字面程式 token。帶前綴呼叫已變更的受理程式仍回 Changed（拒絕）。

## 驗收條件（qa 重驗 AC-108-01）
- stub 端點或真實模型，`ommd -p`（預設 Manual、非互動），模型呼叫 Bash `git status`：受理前被拒。
- `ommd accept-program /usr/bin/git` 後重跑：同一呼叫放行並執行。
- `PATH=./evil git status`、`LD_PRELOAD=./x.so git status`、`$PWD/git status`（cwd 有字面 `$PWD` symlink → /usr/bin）：即使 git 已受理也不自動放行（照原權限流程，非互動 Manual 拒絕）。
- 改動受理程式 → 拒絕，訊息含 `ommd accept-program`。
- AC-108-02／03 行為不變。

## 驗證
- `cargo check --workspace --tests`（merge 後）：通過。
- `cargo test --workspace --no-fail-fast`（merge 後）：跑 3 次全量；第 2 次無任何 FAILED；第 3 次加總 1637 passed、1 failed（`d018_input_echo::d018_backspace_edits_line`，PTY 啟動逾時、輸出為空、10 秒）。該測試檔單獨重跑 3 次皆 4 passed／0 failed，屬負載下時序不穩，與本任務無關。
- `module_lint.py`：MODULE-LINT OK 428。

## 未做
- 無：退回檔沒有標示屬其他任務的條件。
- 已知限制（非本輪退回項）：核對與執行之間檔案被替換（TOCTOU）無法由閘門排除；使用者受理 `env`、`sh` 等可代為執行任意程式的程式，等同自行放行任意程式。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
