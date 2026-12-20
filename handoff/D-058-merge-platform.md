**Task ID:** D-058
**PR:** #477 https://github.com/wusung/oh-my-moda/pull/477
**分支：** D-058-swe-20261940
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-058-swe-20261940
**Head：** e35f4977ab9f2ab41ddb6a2df538431f747de491
**標題：** D-058: 權限模式值接受 Claude Code camelCase
**開立：** task_pr.py 2026-12-20 11:58:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-058
**分支：** D-058-swe-20261940
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-058-swe-20261940

## 本次修正（swe-20261959）
- 原因：PR #477 與 main 衝突（推進器退回，分類實作缺陷）。
- `git merge main`（未 rebase）；唯一衝突 `scripts/module-baseline.json` 的 `settings.rs` 列（本分支 1503／main 1514），取合併後實際行數 1497（只下修）。
- 驗證：`module_lint.py` MODULE-LINT OK 396；`cargo check --workspace --tests` OK；`cargo test --workspace --no-fail-fast` exit 0（passed=1543 failed=0）。
- 筆記：`docs/notes/swe/D-058.md`。

```
37925da2f D-058: merge main 解 module-baseline.json 衝突（settings.rs 基準取合併後 1497）
5c9d0c7e5 D-058: 權限模式值接受 Claude Code camelCase
```

## 問題
`PermissionMode` 只 derive `Deserialize`、無 serde 改名，settings 只接受 PascalCase；Claude Code 的 `"bypassPermissions"` 等 camelCase 值被當 unknown variant（qa rc.7 D-034 疑點 X2）。`permissions.defaultMode`（CC 鍵名）被忽略。`--permission-mode` 只接受 manual/plan/accept/auto。

## 修法
- `PermissionMode` 移至 `crates/oh-my-moda-config/src/permission_mode.rs`（settings.rs 以 `pub use` 重新匯出）。
- 單一解析函式 `PermissionMode::from_str_value`（不分大小寫），設定檔（自訂 `Deserialize`）與 CLI `parse_permission_mode` 共用。
- 錯誤訊息：`invalid permission mode "<值>": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto'`。
- `Serialize` 輸出 camelCase（`Manual` → `default`）。
- `permissions.defaultMode`：載入時 `normalize_default_mode` 移到 `mode`；兩者並存以 `defaultMode` 為準。

## 值對照表
| Claude Code | ommd 變體 | 另接受的舊值 | 序列化 |
|---|---|---|---|
| `default` | `Manual` | `Manual`、`manual` | `default` |
| `acceptEdits` | `AcceptEdits` | `AcceptEdits` | `acceptEdits` |
| `plan` | `Plan` | `Plan` | `plan` |
| `bypassPermissions` | `BypassPermissions` | `BypassPermissions` | `bypassPermissions` |
| `dontAsk` | `DontAsk` | `DontAsk` | `dontAsk` |
| `auto` | `Auto` | `Auto` | `auto` |
| （無） | `Accept`（ommd 專有） | `Accept`、`accept` | `accept` |

## 驗收條件（測試）
- `crates/oh-my-moda-config/tests/d058_permission_mode_names.rs`：(a) camelCase 六值；(b) PascalCase 舊值；(c) `defaultMode`／`mode` 皆接受、並存以 `defaultMode` 為準；(d) 不合法值報錯且含合法值；(e) CLI value_parser 委派函式接受 `bypassPermissions`；另驗序列化 camelCase。
- `crates/oh-my-moda-cli/tests/d058_permission_mode_cli.rs`：`ommd --permission-mode <六值|manual> --version` 成功；`yolo` 失敗且 stderr 列出合法值。

## 舊碼 FAIL 證據
舊碼（27cfa855d）跑 (a)(c)：`a_camel_case_values_parse ... FAILED`（unknown variant `default`）；`c_default_mode_and_mode_keys_both_accepted ... FAILED`（`defaultMode` 被忽略）。

## 範圍外
`/permission-mode` 斜線命令（oh-my-moda-agent/src/slash_commands.rs）仍自有 manual/plan/accept/auto 解析，未在本單更動。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #477 ef07ef911460d4cd5df7f3e8cd514e554ceb3e42（pr_merge.py）
