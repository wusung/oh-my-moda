**Task ID:** D-287
**PR:** #841 https://github.com/wusung/oh-my-moda/pull/841
**分支：** D-287-swe-20262453
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-287-swe-20262453
**Head：** cccd8b9121ad7b730dc2d925bf354224b99bb678
**標題：** D-287: 登記目錄不依 HOME 環境變數
**開立：** task_pr.py 2026-12-26 06:16:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
- 沙箱登記目錄改由 passwd 家目錄決定（`link_registry::registry_home()`，`getpwuid_r(geteuid())`），不再看 `$HOME`。寫入端 `registry::dir()` 與讀取端 `current()` 共用同一函式。
- 同一 OS 使用者的所有會話，不論 `HOME` 為何，讀寫同一份登記。對應 AC-073-44 的 HOME 分離情境（D-226 驗收 #44 FAIL 的根因）。
- 不改：`trust.rs`、0700／0600、沙箱內唯讀遮蔽、`make_reachable`；無 `#[ignore]`。

## 測試隔離（lead 裁決 A，2026-12-26）
- `oh-my-moda-config` 新增 cargo feature `test-registry-root`，僅 cli 的 dev-dependency 啟用（release 不編入）。該 feature 下，若設定 `OMMD_TEST_REGISTRY_ROOT`，登記根目錄改用它；未設定時仍為 passwd 家目錄。
- `sa314_support::Env` 的每個會話都把 `OMMD_TEST_REGISTRY_ROOT` 指向自己的 tempdir，測試不觸碰真實家目錄。
- 移除會動真實 `~/.local` 的兩段（`chmod 000` 與 `mv`），改為 tempdir 內重建。

## 覆蓋變更（請 QA 知悉）
- 新增 `a_session_with_another_home_ignores_the_swap`（HOME 分離，含同 HOME 對照）。修正前實跑 FAILED：`home2：會話二執行了換上的 hook`。
- `the_registry_cannot_be_made_unreachable`：改在 tempdir 內重建（`allowWrite` 涵蓋登記根目錄），斷言不變。
- `the_registry_is_out_of_reach_inside_the_sandbox`：移除真實 `~/.local` 的 `mv`；結尾「登記路徑被改寫」段以 tempdir 等價重建，已通過。
- 已知差異：`allowWrite` 須涵蓋登記根目錄，才會觸發 `bwrap.rs` 的「無法保護符號連結的登記」拒絕（與原測試在 HOME 下由 `~` 涵蓋等價）。

## 驗證（本機，隔離環境）
- `cargo check --workspace --tests`：EXIT=0
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 1042`
- `OMMD_TEST_REGISTRY_ROOT=<tmp> cargo test --workspace --no-fail-fast`：WS_EXIT=0；`test result` 共 336 行，全部 ok，無 FAILED。
- `tests/d226_sandbox_links`：22 passed; 0 failed。
- 真實登記 `~/.local/state/ommd/sandbox`：測試前後 mtime 皆為 2026-12-26 05:42:07，僅含 `lock`，未寫入 `links.json`。

## fail-open 疑點（另登錄 defect，不在本 PR 修）
- `link_registry.rs` `current()`：讀取登記失敗 → 空 `Expected` → `place()` 回 `Direct` → 直接開啟 `ommd.json`。
- 程式碼推斷，未實跑；可達性取決於沙箱能否改動登記路徑的祖先且 masking 未涵蓋。

## 已知風險
- `OMMD_TEST_REGISTRY_ROOT` 未設定、且 feature 啟用時，回到 passwd 家目錄（維持 CI 行為）。本機跑測試必須設定此變數，否則會寫真實登記。
- 本 PR 不合併；合併由 pr-merge.sh 腳本處理。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
