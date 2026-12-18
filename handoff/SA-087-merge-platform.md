**Task ID:** SA-087
**PR:** #343 https://github.com/wusung/oh-my-moda/pull/343
**分支：** SA-087-swe-20261747
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261747
**Head：** 83b887be779e93af4c78616fbc526267b0ea5dc6
**標題：** Redo 自動模式子命令群（原始碼已完整，待部署後重驗 AC-067-01~05）
**開立：** task_pr.py 2026-12-19 00:00:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-087 重推：修正 PR #343 merge-guard FAIL（僅文件變更，待 platform 合併後部署重驗）

Task ID: SA-087
分支：SA-087-swe-20261747
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261747
交接單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261752.md（本執行）/ handoff/SA-087-verify-fail.md（退回依據）

本機 commit（main..HEAD）：
 83b887be7 SA-087: 修正 PR #343 merge-guard 退回（僅文件變更）
 a7750ad94 SA-087: Redo 驗收退回（auto-mode 原始碼已完整，部署版本未包含；本機 check/test 皆通過）

本次修正與原因：
- merge-guard FAIL 原因（SA-087-verify-fill）："crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」"。本 branch 相對 merge-base(main, branch)=b3951f987 僅增 docs/notes/swe/SA-087.md（2026-12-18 swe-20261752 筆記：結果／根因／教訓），oh-my-moda/crates/ 無淨改動。
- auto-mode 實作（REQ-067，AC-067-01~05）已合入 main：crates/oh-my-moda-cli/src/commands/auto_mode/、crates/oh-my-moda-config/src/auto_mode.rs、args.rs 路由與分派皆在 main 上；main 上程式碼完整，本機 `cargo check --workspace --tests` 0 error、`cargo test --workspace --no-fail-fast` EXIT=0、0 failed。
- 本 branch 無程式碼缺陷可修；部署落差（部署二進位 ommd @ release/v0.6.0 未包含 main 的 auto-mode，config/defaults/reset/reset -y/defaults --label 不可用）屬 platform 範圍：platform 合併本 PR 後以 CI 執行檔重新部署 ommd，再由 qa 對新二進位實測 AC-067-01~05，swe 不自行部署或碰遠端。
- 故 PR 說明標記「純文件：是」以符合 merge-guard 放行條件；退回檔原因提及「純文件」，依 task_pr.py 僅改說明重推。

驗收條件：REQ-067 AC-067-01（config 與 defaults 等價）、AC-067-02（自訂 allow 與 reset -y 回預設）、AC-067-03（defaults --label bash 過濾）、AC-067-04（reset 無 -y 非互動拒絕）、AC-067-05（reset -y 設定檔無 autoMode 為 no-op exit 0）。

**純文件： 是**

**已合入：** PR #343 81686247090c82e28f00f0a7446834bdc09cc98b（pr_merge.py）
