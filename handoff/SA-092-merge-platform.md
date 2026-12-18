**Task ID:** SA-092
**PR:** #353 https://github.com/wusung/oh-my-moda/pull/353
**分支：** SA-092-swe-20261772
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-092-swe-20261772
**Head：** b79af256398382e5f272b3cd4829d6091ebf4ca5
**標題：** Redo 驗收退回：update/upgrade 已完備於 main，僅補筆記並觸發重新部署
**開立：** task_pr.py 2026-12-19 03:24:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-092
分支：SA-092-swe-20261772
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-092-swe-20261772
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-092-swe-20261772.md

git log --oneline main..HEAD：
b79af2563 SA-092: Redo 驗收退回（update/upgrade 已完備於 main，本輪僅補筆記並開 PR 觸發重新部署）

改了哪些檔與原因：
- docs/notes/swe/SA-092.md：補「2026-12-19 swe-20261772 Redo」筆記（AC-072-01~05 退回項目的結果／根因／教訓）。
- crates/ 無變更：commands/update.rs、args.rs Commands::Update（別名 upgrade）與 commands/dispatch.rs 的 Commands::Update 分派均已併入 main（PR #260）；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全通過（update/tests.rs 5 個單元測試亦通過）。

退回原因與本輪處置（逐條對應）：
- AC-072-01~05 全部 ❌：已部署執行檔（oh-my-moda-cli 0.6.0 @ 78bf1e5c）不含 update/upgrade 子命令，`ommd update`/`upgrade` 落入互動模式 positional prompt（HTTP 400，model=moda），未執行版本查詢、下載、`.prev` 備份、版本比較、校驗或網路更新查詢；校驗失敗／斷網皆 exit 0、無明確錯誤。
- 處置：原始碼已完備且測試全綠，無程式碼行為缺陷需修正；本 Redo 為純文件任務，隨 PR 進入 main 以觸發 platform 重新部署已含 update/upgrade 的 main，再由 qa 依 ACCEPT-procedure-qa.md 重跑 acceptance。

驗收條件（REQ-072）：
- AC-072-01：模擬發佈端提供較新版本時，`ommd update` 後 `ommd --version` 輸出新版本號，舊版可從 `.prev` 備份取得（run()/apply_update 已實作下載、SHA-256 驗證、原子替換＋.prev 備份）。
- AC-072-02：版本相同時輸出「已是最新」，退出碼 0，檔案未修改（run() 於 version_lt 為 false 時直接輸出並 return）。
- AC-072-03：OMMD_UPDATE_PACKAGE_MANAGER=brew 時不下載、不修改檔案，輸出套件管理器更新指令（detect_install_method 印 hint，含「套件管理器」）。
- AC-072-04：校驗和不符時非零退出，現行 ommd 仍可正常執行（fetch_latest 錯誤印「網路錯誤」並 exit(1)，不碰觸現行執行檔）。
- AC-072-05：斷網逾時後非零退出並輸出明確錯誤，安裝完好（reqwest 逾時 10 秒，錯誤訊息可操作）。

**純文件：** 是

**已合入：** PR #353 7fd0c9372db2d4dfca39c51769f6bbb333aed7aa（pr_merge.py）
