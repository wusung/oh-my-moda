**Task ID:** D-267（REQ-063 FR-063-07 `plugin details`；外掛來源顯示）
**來源：** 驗收實測 D-267（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-267.md`）：AC-063-04、15～19 全部 PASS；另列疑點：`ommd plugin details <名稱>` 對本機路徑安裝的外掛顯示 `Path: default` 與 `✗ Plugin path 'default' does not exist`
**Triage 日期：** 2026-12-26
**Backlog 狀態：** D-267 為 Deployed（swe-20262385）。本單為新的功能缺陷，不影響 D-267 原驗收條件（已 PASS）。

## 判定

**需修。** 分類：實作缺陷（`plugin details` 對本機安裝的外掛顯示錯誤路徑）。優先度：Medium。

## 根因（程式碼讀取，未實跑）

1. `crates/oh-my-moda-cli/src/commands/plugin/details.rs`：依名稱查註冊表時，`path_to_show` 取自 `p.source`（`:17` 附近的 `.map(|p| p.source.clone())`）。
2. `p.source` 是安裝來源的**標籤**，不是路徑：本機安裝未指定 `@marketplace` 時為 `"default"`（`crates/oh-my-moda-cli/src/commands/plugin/install.rs:364-374`）；`list` 也以 `source=default` 顯示。
3. 實際安裝位置存在 `InstalledPlugin.path`（`plugin/state.rs:22`，D-092），`install.rs:194` 以 `persistent_path()`（`:145-152`）寫入正規化的絕對路徑。`details` 完全沒有讀 `p.path`。
4. 結果：名稱查得到，路徑卻是 `default`，`Path::exists()` 為假，輸出 `✗ Plugin path 'default' does not exist`。這與 QA 的觀察一致（外掛名 demo、up-root 皆然）。
5. 與 FR-063-07 的關係：`details` 須顯示元件清單；目前分支在路徑檢查就結束，無法列出元件。

## 疑點：退出碼

- QA 記錄 exit 0。依程式碼，`details.rs` 在路徑不存在時呼叫 `std::process::exit(1)`，因此預期 exit 1。
- 可能原因：QA 的包裝（管線、`tee`）遮蔽了退出碼。**未確認**，交 swe 重現時以直接執行（不經管線）的 `$?` 判定，並在 Reply 寫明實測值。

## 修正方向（triage 裁定）

- 註冊表有 `path` 時，以 `path` 為 `path_to_show`；沒有 `path`（例如 `managed-redirect:*`，`state.rs:54-58` 的 `path: None`）時，才以 `source` 查找，且不把標籤當路徑顯示。
- 無法取得路徑時（既無 `path` 也非存在路徑），輸出說明而非 `Path: <標籤>`；退出碼維持 1。
- `Path:` 行顯示實際用來讀取的路徑。
- 不改 `install` 寫入 `path` 的行為，不改 `list` 的 `source=` 顯示（標籤語意本來如此）。

## 驗證（swe 必做，貼實跑輸出）

1. 單元或整合測試（`crates/oh-my-moda-cli/tests/` 內 plugin 相關測試檔）：本機目錄安裝後 `details <名稱>` 列出元件、`Path:` 為安裝目錄絕對路徑、退出碼 0。
2. `managed-redirect:*` 條目（`path: None`）的 `details` 不輸出 `Path: managed-redirect:…` 作為路徑，且有明確說明。
3. 不經管線直接執行，貼 `details` 失敗情境的 `$?`。
4. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
5. 交 qa 重跑 `details` 驗證（`demo`、`up-root`），並確認 AC-063-04、15～19 不退步。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-267-verify-fail.md`（`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-267 原分支修。
- swe 名額滿時由推進器排隊。
- PM：D-267 狀態改回 In Progress 或登錄新 defect，依據本單。

## Reply

- 決定：需修，實作缺陷；修正方向如上。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-267-verify-fail.md`。
- 未實跑：本次未執行 `cargo` 或 `tests/acceptance/D-267.sh`；根因為程式碼讀取，退出碼疑點待 swe 重現。
