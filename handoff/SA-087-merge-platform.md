**Task ID:** SA-087
**PR:** #343 https://github.com/wusung/oh-my-moda/pull/343
**分支：** SA-087-swe-20261747
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261747
**Head：** a7750ad949073148331d346764af170335a1aa65
**標題：** Redo 自動模式子命令群（原始碼已完整，待部署後重驗 AC-067-01~05）
**開立：** task_pr.py 2026-12-18 23:38:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-087 Redo：auto-mode 驗收失敗退回修正

Task ID: SA-087
分支：SA-087-swe-20261747
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261747
交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261747/handoff/SA-087-swe-20261747.md
本機 commit（main..HEAD）：
 a7750ad94 SA-087: Redo 驗收退回（auto-mode 原始碼已完整，部署版本未包含；本機 check/test 皆通過）

逐條對應退回原因的修正：
- AC-067-01~05（驗收檔 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-087.md；QA 實測 2026-12-16 與 2026-12-17 均 FAIL；PM 判定：實作缺陷）。不符條件：`ommd auto-mode` 子命令群在部署二進位 ommd @ 78bf1e5c（release/v0.6.0）中未被 clap 暴露為頂級子命令（config/defaults/reset/reset -y/defaults --label 全部不可用，回 HTTP 400 或 unexpected argument）。
- 本 worktree 原始碼（main）已完整實作 auto_mode：crates/oh-my-moda-cli/src/commands/auto_mode/{config,defaults,critique,reset}.rs、tests.rs；args.rs 新增 `Commands::AutoMode(AutoModeCommands)`；dispatch.rs 新增 `AutoMode` 分派臂；config crate AutoModeRule／AutoModeSettings／default_auto_mode_settings 與 from_file `section!("autoMode", AutoModeSettings)`。
- 本機驗證：`cargo check --workspace --tests` 0 error；`cargo test --workspace --no-fail-fast` 全通過（含 auto_mode/tests.rs AC-067-01/02/03 邏輯測試）。
- 處置：swe 層無原始碼缺陷可修，缺陷為實作／部署對不上（部署二進位位於 release/v0.6.0，未包含 main 的 auto-mode 變更），非需求待釐清。本輪無程式碼變更，僅補交 2026-12-18 swe-20261747 Redo 筆記（docs/notes/swe/SA-087.md：結果／根因／教訓）。
- 重驗：須由 platform 合併後以 CI 執行檔重新部署 ommd，再由 qa 對新二進位實測 AC-067-01~05；swe 不自行部署或碰遠端。

驗收條件：REQ-067 AC-067-01（config 與 defaults 等價）、AC-067-02（自訂 allow 與 reset -y 回預設）、AC-067-03（defaults --label bash 過濾）、AC-067-04（reset 無 -y 非互動拒絕）、AC-067-05（reset -y 設定檔無 autoMode 為 no-op exit 0）。
