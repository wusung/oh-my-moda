**Task ID:** D-159
**PR:** #976 https://github.com/wusung/oh-my-moda/pull/976
**分支：** D-159-swe-20262617
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-159-swe-20262617
**Head：** 1c6f456593a47005fdaf12a3d72391a7dca39c9d
**標題：** D-159: /output-style 立即套用到目前會話；/permission-mode 接受 Claude Code 的模式名稱
**開立：** task_pr.py 2026-12-29 19:31:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-159 與 D-161 併入同一張 PR。

## D-159：`/output-style` 立即套用到目前會話
成因：`SlashCommandHandler::handle_command` 與 `Agent::handle_slash_command` 以臨時 `Agent` 執行斜線命令；`handle_output_style` 只改到臨時物件的 `settings.output_style` 與 `output_styles`，沒有寫回目前會話，所以目前會話不套用，重新啟動後才生效。

修改：
- `crates/oh-my-moda-agent/src/agent.rs` `Agent::handle_slash_command`：執行完斜線命令後，把臨時 agent 的 `settings.output_style` 與 `output_styles.selected()` 寫回本 session，只寫這兩個欄位（不覆蓋整份 settings），取 lock 不跨 `await`。
- `crates/oh-my-moda-agent/src/slash_commands.rs` `SlashCommandHandler::handle_command`：同樣把風格寫回主會話，取 lock 不跨 `await`。
- 未知風格、不帶參數時不改變會話。

盤擊其他會改會話狀態的斜線指令（寫回現況）：`/output-style`（有，本單修正）、`/skill load`（只列出現況，此次不改，由 lead 轉 PM）、`/skill remove`（同）、`/login`（不適用）、`/logout`（不適用）、`/permissions`（不適用）、`/statusline`（不適用）、`/plan`（有，既有）、`/permission-mode`（有，D-161）、`/agent`（不適用）、`/autocompact`（未在範圍）、`/goal`（未在範圍）。

## D-161：`/permission-mode` 接受 Claude Code 的模式名稱
新檔 `crates/oh-my-moda-agent/src/slash_commands/permission_mode.rs`，把 `handle_permission_mode` 從 `slash_commands.rs`（已 770 行，接近 800 上限）移出。
- 名稱解析用既有的 `PermissionMode::from_str_value`，不另寫對照。
- 可切換：`default`（別名 `manual`）、`acceptEdits`、`plan`、`auto`，以及 ommd 專有的 `accept`（不分大小寫）。
- `bypassPermissions`、`dontAsk` 不能在會話中切換：模式不變，訊息說明要用 `--permission-mode` 旗標。
- `disable_auto_gate.enabled` 為真時，`auto` 不切換，訊息說明已被停用並附上來源；不顯示切換成功。
- 無效名稱：模式不變，錯誤訊息列出可切換名稱。
- 成功與查詢文字維持現有格式（`Permission mode set to: …`、`Current permission mode: …`）。

## 測試
- 單元測試 `slash_commands/permission_mode/tests.rs`：各名稱、大小寫、兩個不可切換模式、無效名稱、閘門停用 `auto`（含對照）。
- 整合測試 `d159_output_style.rs`：切換後 system prompt 立即含風格；切回 Default 不含；設定檔 `outputStyle` 依序正確；`/output-style` 不送給模型；`nosuch` 後風格不變（共 2 項）。
- 整合測試 `d161_permission_mode.rs`：`acceptEdits` 直接執行不詢問；`default` 會詢問且 Ctrl+D 拒絕後檔案不存在；`nosuch` / `bypassPermissions` 仍詢問；閘門啟用後 `auto` 不顯示切換成功且仍詢問（共 3 項）。

## 文件
- 根目錄 `docs/usage.md` 新增 `/output-style 輸出風格` 與 `/permission-mode 斜線命令` 兩節（v0.12.0 起）。
- `docs/notes/swe/D-159.md`：做法與測試結果。

## 測試結果（全部 GitHub QUICK PASS）
1. `check oh-my-moda-agent`：QUICK PASS local 23dbd79df
2. `test --lib oh-my-moda-agent slash_commands`：28 passed，run 52500485235
3. `test oh-my-moda-agent slash`：11 passed，run 52500880657
4. `test oh-my-moda-cli d159_`：2 passed，run 52501177887
5. `test oh-my-moda-cli d161_`：3 passed，run 52501585827
6. `test oh-my-moda-cli d313_`：7 passed，run 52502035731
7. `test oh-my-moda-cli style`：26 passed，run 52502436110

Commit：`a1e1fc4ef`、`4a234ddd5`、`db9b2e343`、`23dbd79df`、`8a3e3c963`。
TASKPR OPEN

**已合入：** PR #976 e020de5f27f4d74929ae17891a231ff376514384（pr_merge.py）
