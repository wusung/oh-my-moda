**Task ID:** SA-074
**PR:** #205 https://github.com/wusung/oh-my-moda/pull/205
**分支：** SA-074-swe-20261480
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261480
**Head：** 0536b3fe72acc3b591180a0f8eee1a89df2a2d27
**標題：** SA-074 Run loop
**開立：** task_pr.py 2026-12-16 16:29:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261480
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261480/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261480.md
**HEAD (main..):**
0536b3fe SA-074: 縮減 interactive_loop 使 module_lint 通過（修 CI lint FAIL）
c5fd89d7 SA-074: 實作 --run 旗標進入持續互動模式（REQ-016）

**本次修正與原因：**
CI lint job=lint（run 49751562230）被 `module_lint.py` 回報 `interactive.rs::interactive_loop 301 > 基準 289`（基準內項目變大）擋下。修正：把 interactive_loop 內的輸入單元處理（slash 指令分派與 exit/quit 結束訊號）抽出為 `handle_input_line`，使主函式回到 277 行（≤ 基準 289）；`--run --print` 與 exit/quit 行為不變（FR-016-01/02/03）。同一 commit 補充 docs/notes/swe/SA-074.md 的 swe-20261482 筆記（結果、根因、教訓）。只修本任務的問題。

**改了哪些檔與原因：**
- crates/oh-my-moda-cli/src/interactive.rs：重構，將 interactive_loop 縮回基準以下；對外行為不變。
- docs/notes/swe/SA-074.md：補 2026-12-16 swe-20261482 筆記段落。

**驗收條件（worktree 本機實測）：**
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast` 全區 0 失敗。
- `module_lint.py`：MODULE-LINT OK。
- AC-016-01 / AC-016-02：僅重構函式內部，--run 與非 --run 對外行為不變。

CI 仍為最終判定。本輪結束：不合併、不移除 worktree、不直接執行 gh，推進器之後會開 review tab 與關 tab。

**已合入：** PR #205 08ae9c41eaa174d6ffd21d8b88d86b11306a785c（pr_merge.py）

## Reply（協調員裁決，2026-12-17）

**根因：** 部署二進位 ommd @ 78bf1e5c 建置自 release/v0.6.0 分支（Dec 15），該分支的 `args.rs` 不含 `--run` 旗標（無 `pub(crate) run` 與 `--run` 註解）。PR #205 (SA-074) 已合入 main（merge commit 08ae9c41），實作了 `--run` long-only 旗標（`args.rs` line 279 `pub(crate) run: bool`，註解 REQ-016 / FR-016-01），並將 `interactive_loop` 縮回 module_lint 基準以下。但 release/v0.6.0 未同步，故部署二進位不認識 `--run`，AC-016-01 失敗。**這不是原始碼缺陷，也不是需求待釐清，是部署管線／版本同步問題：release/v0.6.0 落後於 main，未重新建置部署。** 不以「缺陷」登記 PM defect。

**裁決：** 修到好（擋出版，triage 裁決）。依 release.md 第 115-120 節 hotfix 流程：PM 執行 `bash scripts/release-plan.sh --hotfix v0.6.0 SA-074`，release.sh 從 v0.6.0 正式版 tag 重建 `hotfix/v0.6.1`，cherry-pick PR #205 合併（08ae9c41），CI PASS 後部署並行槽並打正式版 v0.6.1，再以新二進位重跑 SA-074 驗收（AC-016-01、AC-016-02 皆須 PASS）。

**派發：** 派發 rel-swe 在 hotfix/v0.6.1 分支上執行同步＋重建＋重新驗收；完成後於本檔寫回執行結果與部署版本號。不直接 push main（handoff/ 為敏感路徑，需經 PR）；release/* 分支 agent 不得直接寫入（git-guard）。
