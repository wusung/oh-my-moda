**Task ID:** D-287
**PR:** #841 https://github.com/wusung/oh-my-moda/pull/841
**分支：** D-287-swe-20262453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-287-swe-20262453
**Head：** c1c1f05a80fc1123b54543a92469d04a98f0799d
**標題：** D-287: 登記目錄不依 HOME 環境變數
**開立：** task_pr.py 2026-12-26 06:55:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
- 修正 review FAIL（`handoff/D-287-verify-fail.md`）：`tests/d141_sandbox_settings.rs` 的 `Env::ommd()` 與 `tests/sa317_managed_sandbox.rs` 的 `secret_readable()` 直接 spawn ommd，原本只設 `HOME`，未設 `OMMD_TEST_REGISTRY_ROOT`，外層未設變數時會寫真實登記。
- 兩處各加一行 `OMMD_TEST_REGISTRY_ROOT` 指向本 tempdir（`root.join("registry")`／`home.join("registry")`），與 `sa314_support::Env` 同一 seam。僅測試建置生效（`test-registry-root` feature）。
- 筆記：`docs/notes/swe/D-287.md` 新增 `## 2026-12-26 swe-20262456`，同一 commit。

## 本次修正與原因
- 根因：裁決 A 的 seam 只加在 `sa314_support::Env`；其他直接 spawn ommd 的測試沒有逐一設定。上一輪以全域 `OMMD_TEST_REGISTRY_ROOT` 驗證整個 workspace，未能看出個別 spawn 點漏設。
- 掃描：`rg` 列出 sandbox 相關測試中直接 spawn ommd 且不含 seam 的檔案，結果為 d141、sa317（已修）；`d052_mcp_session_load.rs`、`network_support/mod.rs` 只在註解或未啟用 sandbox，不在本次範圍。

## 未做項目
- 無。退回檔未列「屬其他任務」條件。

## 驗證（本機，worktree `oh-my-moda/`）
- `cargo check --workspace --tests`：`Finished \`dev\` profile`（無 error）。
- 單檔（不設全域變數，僅各 spawn 點自帶 seam）：`d141_sandbox_settings` 10 passed；`sa317_managed_sandbox` 4 passed。
- 全 workspace：`OMMD_TEST_REGISTRY_ROOT=<tmp> cargo test --workspace --no-fail-fast`，exit 0；338 個 `test result` 行全部 ok，0 failed；`d226_sandbox_links` 22 passed。
- 真實登記 `~/.local/state/ommd/sandbox`：執行前後 mtime 皆 `2026-12-26 05:42:07`，僅含 `lock`，無 `links.json`。
- 未在無全域變數下跑全 workspace（會寫真實登記）；無全域變數的保證以上述兩檔單獨執行與 spawn 點核對取代。

## 驗收條件（沿用 D-287-lead.md 裁決 A）
- 登記目錄仍由 passwd 家目錄決定；測試只透過 seam 寫 tempdir；`serial()` 保留；不改 `trust.rs`、不加 `#[ignore]`。
- fail-open 疑點（`link_registry.rs` `current()`）另登錄 defect，不在本 PR 修。

## 提交
```
c1c1f05a8 D-287: 測試隔離補齊 d141／sa317 的登記根目錄 seam
cccd8b912 D-287: 登記目錄不依 HOME 環境變數
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
