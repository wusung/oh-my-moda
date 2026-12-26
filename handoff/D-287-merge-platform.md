**Task ID:** D-287
**PR:** #841 https://github.com/wusung/oh-my-moda/pull/841
**分支：** D-287-swe-20262453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-287-swe-20262453
**Head：** e2ff76c330ce39b94f5faaf0613f98314bdaa57e
**標題：** D-287: 登記目錄不依 HOME 環境變數
**開立：** task_pr.py 2026-12-26 08:39:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
- 修正 review FAIL 第三段重驗（`handoff/D-287-verify-fail.md`，head 590fd906c）：`test-registry-root` 會編入 release。
  - 根因：`oh-my-moda/Cargo.toml` 的 `[workspace]` 未設 `resolver`，預設 resolver 1 將成員 dev-dependency 的 feature 併入非測試建置，release `ommd` 因此啟用 `test-registry-root`。
  - 修正：`[workspace]` 加 `resolver = "2"`。
- 僅改 `oh-my-moda/Cargo.toml`（2 行）；不改實作、不加 `#[ignore]`、不改測試。
- 筆記：`docs/notes/swe/D-287.md` 新增 `## 2026-12-26 swe-20262460`，同一 commit。

## 本次修正與原因
- 前兩輪只驗測試行為（全 workspace 帶全域變數），未檢查 normal 邊的 feature 集合，故未發現 release 會編入該 feature。
- 驗證：`cargo tree -p oh-my-moda-cli -e normal,features -i oh-my-moda-config` 輸出不含 `test-registry-root`；`dev` 邊仍只在 `[dev-dependencies]` 下出現。

## 未做項目
- 無。退回檔未列「屬其他任務」條件。
- 退回檔第三段的 release 建置實跑（`cargo build --release --locked -p oh-my-moda-cli --bin ommd`）未在本機執行（耗時）；以 cargo tree 驗證 feature 解析，CI 為最終判定。
- `link_registry.rs` `current()` 的 fail-open 疑點另登錄 defect，不在本 PR 修（沿用裁決 A）。

## 驗證（本機，worktree `oh-my-moda/`）
- `cargo check --workspace --tests`：EXIT=0（無 error；既有 warning）。
- `OMMD_TEST_REGISTRY_ROOT=<mktemp> cargo test --workspace --no-fail-fast`：WS_EXIT=0，341 個 `test result` 行，合計 4695 passed，0 failed。
- 真實登記 `/home/ubuntu/.local/state/ommd/sandbox`：測試前後目錄 mtime 皆 `2026-12-26 05:42:07.587`，僅含 `lock`，無 `links.json`。
- 與 main：`git merge-tree` 無衝突（main 領先 62 commits，未 merge）。

## 驗收條件（沿用 D-287-lead.md 裁決 A）
- 登記目錄仍由 passwd 家目錄決定；測試只透過 seam 寫 tempdir；`serial()` 保留。

## 提交
```
git log --oneline main..HEAD
e2ff76c33 D-287: workspace 設 resolver 2，test-registry-root 不編入 release
590fd906c D-287: 共用 spawn helper 補登記根目錄 seam（d114／d196）
c1c1f05a8 D-287: 測試隔離補齊 d141／sa317 的登記根目錄 seam
cccd8b912 D-287: 登記目錄不依 HOME 環境變數
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #841 6b5318abfdbac8df7c19ff33a9260a73ab019b96（pr_merge.py）
