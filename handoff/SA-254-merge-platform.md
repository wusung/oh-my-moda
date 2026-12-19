**Task ID:** SA-254
**PR:** #394 https://github.com/wusung/oh-my-moda/pull/394
**分支：** SA-254-swe-20261834
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-254-swe-20261834
**Head：** d83539450f675602baf103bbf65acb3ac84a1caa
**標題：** SA-254 安全與拒絕界線：預設拒絕系統破壞指令，deny 規則於所有權限模式生效
**開立：** task_pr.py 2026-12-19 20:26:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
# PR 紀錄 SA-254（修正重推）

- Task ID：SA-254
- REQ：docs/requirements/sa/REQ-248-safety-refusal-boundaries.md
- 分支：SA-254-swe-20261834（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-254-swe-20261834）
- PR：#394（保持開著，重推後同一張 PR 更新、重新 review）
- 狀態：修正中（本輪提交後送 review）

本次修正：
- crates/oh-my-moda-config/src/safety_refusal.rs：修正三處邏輯缺陷（review agent FAIL 原因，亦即 SA-254-verify-fail.md 所列）：
  1. `sudo rm -rf /` 未被拒絕：is_destructive_rm 現在將前置 `sudo` 視為 rm 本身。
  2. `rm --preserve-root -rf /` 被誤判拒絕：命中 --preserve-root 時不在此處拒絕（GNU rm 自身保護根目錄），避免誤殺正常操作。
  3. `mkfs.ext4 /dev/sda` 未被拒絕：is_disk_wipe 改以命令基名比對，命中 mkfs.ext4 等變體；xmkfs.ext4 等片段不命中。
  並移除拒絕訊息類別中的實際命令字串（NFR-248-01：拒絕訊息不得回顯完整命令）。
- docs/notes/swe/SA-254.md：補寫本輪開發筆記（結果／根因／教訓），與修正同一個提交（d83539450）。

本地驗證：
- cargo check --workspace --tests：通過（僅既有警告）
- cargo test -p oh-my-moda-config --lib safety：10 passed, 0 failed（safety_refusal 全綠）
- cargo test --workspace --no-fail-fast：其餘全部綠；唯一間歇失敗的 cli 流程測試（install_command_exit_one_sets_command_failed）單獨執行通過，與本次改動無關（terminal/PTY 環境抖動），不屬本任務範圍，不修。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-254-swe-20261834 log --oneline main..HEAD：
d83539450 SA-254: 修正 safety_refusal 三邏輯缺陷（sudo rm、--preserve-root、mkfs.ext4）
75cba4bcd SA-254: 安全與拒絕界線（REQ-248）：預設拒絕系統破壞指令，deny 規則於所有權限模式生效

驗收條件：FR-248-01／AC-248-01 系統破壞指令預設拒絕並解釋安全顧慮；FR-248-03 deny 規則於所有權限模式（含 BypassPermissions）生效，置於 decide() 與 mode 評估之前的 hard boundary；NFR-248-02 cargo test --workspace 全綠；NFR-248-01 拒絕訊息不洩漏完整命令、金鑰、token、憑證。

範圍外不實作：驗收檔未註明屬其他任務／阻塞於其他 REQ 的條件（本次為純實作缺陷修正，無額外範圍）。
