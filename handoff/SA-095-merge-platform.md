**Task ID:** SA-095
**PR:** #414 https://github.com/wusung/oh-my-moda/pull/414
**分支：** SA-095-swe-20261876
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261876
**Head：** e5f98ed10a976c0f6191388e1207d8fe346343fc
**標題：** Redo：/copy 程式碼已就緒於 main，驗收失敗歸因部署滯後
**開立：** task_pr.py 2026-12-20 02:10:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-095 Redo（驗收失敗退回）

- Task ID：SA-095
- 分支：SA-095-swe-20261876
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261876
- 派工單：handoff/SA-095-swe-20261876.md
- git log --oneline main..HEAD：
  e5f98ed10 SA-095: Redo 筆記，記錄驗收 FAIL 根因為已部署 ommd 二進位未含 /copy 實作；程式碼與 main 同版且本機 cargo check/test 全通過

**純文件：** 是

## 退回原因與對應
驗收檔 docs/acceptance/SA-095.md：AC-095-01/02/04 判 ❌、AC-095-03/05 判 ⏭，PM 2026-12-19 判定 ACCEPTANCE FAIL。退回原因：黑箱驗收腳本驅動的已部署 ommd（@ ea688b711，2026-12-20 重驗）未包含 d31b15be2 後的 /copy 實作，模型將 /copy 當自然語言，無複製行為；AC-095-05 需回應進行中佇列，本架構固有 ⏭。

## 本輪修正
本 worktree 程式碼與 main 同版，已完整實作 /copy（copy_command.rs：剪貼簿寫入、無剪貼簿時 w 寫檔降級、互動式選擇器；slash_commands.rs：/copy 分派）與 REQ-075 輸出樣式（output_style.rs：find_exact 大小寫敏感 settings 比對、失敗退回 Default；agent.rs：Agent::new 從 settings.output_style 種子 selected、system_prompt_parts 依 keep_coding_instructions 與 source 移除/保留內建 SWE 指令）。無 crates/ 程式碼須新增或修正。

## 驗證（本機，2026-12-20）
- cargo check --workspace --tests：通過（無 error；僅預先存在的 unrelated warning）。
- cargo test --workspace --no-fail-fast：全部通過，0 failed（copy_command 8、output_style 14、agent output_style 2 測試皆 ok）。

## 驗收條件
- AC-095-01/02/04：依賴已部署 ommd 更新為包含 /copy 實作後方可重驗（部署由 platform/triage 排程，非本 worktree 可修正）。
- AC-095-03/05：⏭，需互動式選擇器送鍵與回應進行中佇列，本架構固有。

**已合入：** PR #414 fd6e41905f2c997100bb7e5ec64cb795a08ec083（pr_merge.py）
