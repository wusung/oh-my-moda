**Task ID:** D-117
**PR:** #603 https://github.com/wusung/oh-my-moda/pull/603
**分支：** D-117-swe-20262209
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209
**Head：** 6367aa747b9905a75791075e68a339a948a4dc51
**標題：** D-117: 專案層設定不得放寬權限模式
**開立：** task_pr.py 2026-12-22 23:41:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-117｜**分支:** `D-117-swe-20262209`｜**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-117-swe-20262209`

## 摘要

repo 內的設定檔原本可以自行關閉權限核准：專案層設 `permissions.defaultMode: "bypassPermissions"` 或 `permissions.prompts: "auto"`，`ommd -p` 就會免核准執行 Bash。現在這些值在設定合併前移除，改用較低優先層的值，並在 stderr 印一行警告。

規格：REQ-293 FR-293-13／AC-293-12、REQ-289 FR-289-03／AC-289-04。

## 本輪更新（衝突退回後，swe-20262236）

**問題：** GitHub 判定本 PR 為 CONFLICTING。

**原因：** 分支先前併入 D-100，與 main 形成兩個共同祖先，`scripts/module-baseline.json` 因此衝突。

**處理：** 併入 main（7a3e6ead9），合併基底只剩一個。沒有新增或修改 D-117 的程式邏輯。

- `oh-my-moda/docs/usage.md` 的 `permissions.mode` 說明有一處文字衝突，main 的「不建議使用 accept」與本 PR 的「專案層不生效」都保留。
- `scripts/module-baseline.json` 依實測下修：`loop_.rs` 1174 → 1166，移除已符合上限的 `register_effective_tools`。沒有任何數值高於 main。
- 補第三輪筆記。

**測試（HEAD 6367aa747）：**

- `cargo check --workspace --tests` 通過。
- 全套測試分兩部分並行：`--workspace --exclude oh-my-moda-cli` 63 suites、1240 passed、0 failed；`-p oh-my-moda-cli` 96 suites、872 passed、**2 failed**、1 ignored。
- 失敗的是 `d018_input_echo` 的 `d018_per_key_echo_visible_before_enter` 與 `d018_echo_restored_after_session_exit`，都是等待互動程式逾時，當時機器負載約 40。同一 HEAD 單獨重跑該檔 3 次，每次 4 passed；未再完整重跑 CLI 部分。
- `module_lint.py`：`MODULE-LINT OK`。

## 前一輪修正（review 退回後，ae3fbfa95）

**問題：** 專案檔寫成陣列 `{"permissions":["bypassPermissions"]}` 或 `["default","auto"]` 可繞過守衛，Bash 仍免核准執行，也沒有警告。

**原因：** 守衛以鍵名檢查物件，但 serde derive 的 struct 也接受陣列，會依欄位順序填值，所以解析成功、不觸發 fail-closed。合併時陣列還會取代使用者層的整個物件，`deny` 規則一起消失。

**修法（依 lead 裁決）：** `Settings::from_obj` 要求 `permissions`、`sandbox` 必須是 JSON 物件，否則該區段算解析失敗，走既有的 fail-closed 流程。所有設定層與 managed 同一規則；`ProjectModeGuard::strip()` 未改動。

## 行為變更

下列值寫在專案層（`ommd.json`／`.yaml`／`.yml`、`.claude/settings.json`／`.yaml`／`.yml`、`.claude/settings.local.json`）時不再生效，資料夾已受信任也一樣：

- `permissions.defaultMode`（與舊鍵 `permissions.mode`，含 PascalCase 舊值）的 `bypassPermissions`、`auto`
- `permissions.prompts` 的 `auto`

替代寫法（任一）：

- 寫在使用者設定 `~/.ommd/settings.json`
- 命令列加 `--permission-mode bypassPermissions` 或 `--permission-mode auto`
- 以 `--settings <檔案>` 明示指定，檔案可放在 repo 內

使用者設定、managed、`--settings`／`OMMD_SETTINGS_FILE` 與命令列旗標不受影響；專案層的其他值（`plan`、`acceptEdits`、`prompts: "none"` 等）照舊生效。

另外，任何一層的 `permissions` 或 `sandbox` 寫成陣列時，現在會印警告、忽略該區段，權限相關呼叫一律拒絕，直到設定檔修正為止。字串、數字、`null` 原本就是如此。

## 做法

- `settings/layer_merge/project_mode_guard.rs`：由 `merge_paths()` 在合併 `project`／`local` 層之前呼叫。
- `settings/layer_merge.rs` 的 `object_section()`：解析必須是物件的區段，由 `from_obj` 用於 `permissions`、`sandbox`。
- 與使用者層或 `--settings` 為同一個檔（canonicalize 後相同）時算使用者層。指向其他位置的符號連結仍算專案層。
- 更新 `docs/usage.md` 與 `oh-my-moda/docs/usage.md`。

## 驗收條件與測試

| 條件 | 測試 |
|---|---|
| AC-293-12、AC-289-04 | config 與 cli 的 `tests/d117_project_permission_mode.rs` |
| 陣列、空陣列、字串、數字、`null` 的 `permissions` 不放寬，fail-closed 並警告，使用者的 `deny` 仍在 | `non_object_permissions_fail_closed_and_keep_user_rules` |
| 非物件的 `sandbox` fail-closed，使用者的 `sandbox` 仍在 | `non_object_sandbox_fail_closed_and_keeps_user_sandbox` |
| 所有層與 managed 同一規則 | `non_object_sections_fail_closed_in_every_layer` |
| 端對端：陣列寫法下 Bash 未執行、stderr 有警告、stdout 無警告 | cli `array_permissions_cannot_skip_bash_approval` |

- 前一輪（ae3fbfa95）新增 4 項測試，拿掉物件檢查時全部失敗，修正後全部通過。
- `cargo check --workspace --tests` 通過。
- 前一輪 `cargo test`（分 `-p oh-my-moda-cli` 與 `--workspace --exclude oh-my-moda-cli` 兩部分執行）：155 suites、2053 passed、0 failed、1 ignored。
- CLI 部分第一次執行時 `sa201_paste_collapse` 有 2 項逾時；單獨重跑 3 次與完整重跑 CLI 都通過。這項偶發逾時在 SA-039、SA-104 等筆記已有紀錄，本 PR 未改動。
- `module_lint.py`：`MODULE-LINT OK`。clippy 由 CI 判定。

## 未處理（超出裁決範圍）

`sandbox` 內層的物件（`filesystem`、`network`、`certificate_masking`）同樣由 serde derive 解析。依讀碼推論，內層寫成陣列也會解析成功並取代低層的同名物件，尚未實測。請 lead 決定是否另開任務。

## Commits

```
6367aa747 Merge branch 'main' into D-117-swe-20262209
2b8ca7553 Merge branch 'main' into D-117-swe-20262209
eb2d8e108 D-117: 併入 main 後下修 module-baseline，補第三輪筆記
1b49b35f1 Merge branch 'main' into D-117-swe-20262209
ae3fbfa95 D-117: permissions／sandbox 非 JSON 物件時一律 fail-closed
e61d69c88 D-117: 專案層設定不得放寬權限模式
1423eb787 D-117: 併入已核准的 D-100 分支（PR #597）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

<!-- lead 2026-12-22 23:46 查證，不屬 PR 說明 -->
**衝突已解除：** GitHub 實測 PR #603 head 6367aa747 為 MERGEABLE。D-117-verify-fail.md 於 23:43 追加的「重驗：與 main 衝突」針對舊 head ae3fbfa95，已過期，不需再開 swe。

**已合入：** PR #603 bd7764de86f8941d3d367d7a0e8bdb8940f55209（pr_merge.py）
