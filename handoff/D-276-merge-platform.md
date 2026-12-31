**Task ID:** D-276
**PR:** #1026 https://github.com/wusung/oh-my-moda/pull/1026
**分支：** D-276-swe-20262670
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-276-swe-20262670
**Head：** e4f72cf1d5eec6c254a6c3d48778fe2f5715d944
**標題：** zip 外掛安裝到受管理的目錄，下一個會話可以載入
**開立：** task_pr.py 2026-12-30 09:46:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-276）

以網址安裝 `.zip` 外掛會顯示已安裝，實際上沒有載入：下載的暫存檔在載入前就刪除了。以本機路徑安裝的 zip，刪掉原檔後也不再載入。

現在兩種來源都先解壓縮到 `~/.ommd/plugins/archive/<來源雜湊>/<名稱>` 再登記，下一個會話從這裡載入，原檔可以刪除。

- 同一來源重裝時取代舊版；不同來源的同名 zip 不會互相覆蓋。
- 下載、驗證、換版或寫入安裝紀錄失敗時結束碼為 1，安裝紀錄不變，原有版本仍可使用，不留暫存目錄與下載檔。
- 目錄名稱只含安全字元，換入前檢查位置在 `archive/` 之下。zip 內的 `..`、絕對路徑與符號連結不會寫到外掛目錄外。
- install 命令失敗時，stderr 列出命令，寫法與 `plugin update` 相同；結束碼仍為 0，`--json` 欄位不變。

## 行為變更

- **網址含帳密或查詢字串時，登錄名稱改變。** 登錄名稱會出現在 `plugin list`、會話警告與外掛資料目錄名稱，所以去掉帳密與查詢字串；有查詢字串時加上 `#<來源雜湊>`。解除安裝請用 `plugin list` 顯示的名稱。一般網址不變。
- `--plugin-url` 的錯誤訊息也不再顯示帳密與查詢字串。
- 安裝紀錄檔損壞時，安裝 `.zip` 會停止並以結束碼 1 結束，不再覆寫該檔。其他來源的安裝沒有改。

## 不在這個 PR

- 以清單的 `name` 登錄、移除失效的登錄：由 D-312 處理。
- `plugin uninstall` 不刪除 `archive/` 的內容，與 git 來源相同。

## 測試（GitHub Actions）

- `d276_plugin_archive`：以下一個會話送給模型的請求確認技能已載入；涵蓋刪除原檔、重裝、同名來源、`...zip`、逃出目錄的項目、各種失敗與還原、帳密不外露、install 命令失敗。每個「沒有發生」都有對照。
- 單元測試 `install/archive/tests.rs`：目錄名稱、來源雜湊、登錄名稱、位置檢查。這些測試與 `install/tests.rs` 在 `main.rs` 底下，開 PR 前的快速測試跑不到，只由本 PR 的 CI 執行。
- `oh-my-moda-agent` 與 `oh-my-moda-cli`：`--lib` 與整合測試整套。

## 審查提到的暫存目錄

安裝紀錄寫入失敗時不會留下 `.staging-*`：`Placed::roll_back(self)` 取得所有權，返回時就刪除暫存目錄，早於呼叫端的 `process::exit(1)`。`unwritable_registry_rolls_back` 以同樣的步驟（把 `registry.json.tmp` 建成目錄再重裝）確認沒有殘留，已通過。最後一個 commit 只加上說明這點的註解，行為不變；上列整套測試在前一個 commit `f43a70a12` 執行，之後重跑 `d276_`（13 項通過）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1026 ac43c2b1d24ddc2bbce5ab18d943c1c4100ecbd3（pr_merge.py）
