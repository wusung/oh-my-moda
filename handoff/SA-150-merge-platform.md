**Task ID:** SA-150
**PR:** #1231 https://github.com/wusung/oh-my-moda/pull/1231
**分支：** SA-150-swe-20263041
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041
**Head：** ad5ca89e2ca8820e7274c04a68b557652015a98e
**標題：** SA-150: PreModelSwitch／PostModelSwitch hook 事件（PR 1，重推補 d201 支援事件清單）
**開立：** task_pr.py 2027-01-02 12:54:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-150

## Branch
SA-150-swe-20263041

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041

## 交接單
派工：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-swe-20263075.md
退回：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-verify-fail.md
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-merge-platform.md

## commits (main..HEAD)
ad5ca89e2c SA-150: 修正 d201 支援事件清單，補 PreModelSwitch／PostModelSwitch
246c3fe685 SA-150: 修正 sa150_model_switch settings JSON 格式錯誤
38fb93e99c SA-150: 修正 sa150_model_switch 兩處殘餘編譯錯誤
6494f6660c SA-150: 修正 PreModelSwitch/PostModelSwitch hook 事件與 /model 切換
c8e00fa321 SA-150: 修正 PreModelSwitch onFailure block 與 switch_model_with_hooks Hooks 來源
aa284b0282 SA-150: 修正外掛 hook 測試的 data_dir
9f9a302759 SA-150: 將 session_id/cwd 寫入 Pre/PostModelSwitch hook payload
2a52f94079 SA-150: session_id 永不為空（fallback 產生會話代號）
8d6acc4096 SA-150: model_command session_id 用 active_session（非空）
b970a07dd9 SA-150: 修正 sa150_pre_post_order_and_payload 捕獲檔換行分隔
4c88aa5b41 SA-150: 掛上 /model 觸發點、補外掛 hook 與 ask 順序測試（修正 SA-150-swe-20263047 退回）
681acc16fd SA-150: 掛上 /model 互動觸發點的 PreModelSwitch／PostModelSwitch hook
7dade24312 SA-150: PreModelSwitch／PostModelSwitch hook 事件（PR 1）

## 改了哪些檔與原因
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d201_hook_events.rs：`ommd hooks` 依 `hook_events::SUPPORTED` 輸出；SA-150 將 PreModelSwitch／PostModelSwitch 移入支援事件後，d201 預期陣列未同步，CI `hooks_command_lists_supported_events` 失敗（run 53242060830）。補上兩事件並按字母序排列（本次 commit ad5ca89e2c）。
- docs/notes/swe/SA-150.md：補 `## 2027-01-02 swe-20263075` 筆記節（結果／根因／教訓）。
- 先前 commit（已含於 main..HEAD）：hook/pre_model_switch.rs `judge()` 空輸出視為成功、壞 JSON／無效頂層 `decision` 在 `onFailure:"block"` 時阻擋並記錄失敗（FR-141-07、AC-141-06）；model_command.rs `Hooks` 以 `agent.settings`＋`.with_plugins(agent.plugin_hooks())`＋`.with_agent(a.agent_hooks())` 建立，外掛/代理定義的 PreModelSwitch 參與合併並阻擋切換；`session_id`/`cwd` 填實值（`interactive.rs` 傳 `current.id`）；切到同一模型不觸發 Pre/Post；`ask` 理由用 `for_stdout` 跳脫；Post `systemMessage`/`failures` 印出、`additionalContext` 經 `hold_prompt_contexts` 進下一個請求。

## 驗收條件
- PreModelSwitch／PostModelSwitch 從 UNSUPPORTED 移入 SUPPORTED，`ommd hooks` 列出兩事件。
- `/model` 觸發點：Pre block 維持舊模型並說明原因；ask 答 `n` 不切換且回答行不當成下一個 prompt、答 `y` 切換；切換生效後才跑 Post；Post `additionalContext` 進下一個請求、`systemMessage` 印出。
- 同一模型不觸發 hook；`session_id`/`cwd` 非空（NFR-141-07）；外掛/代理定義的 PreModelSwitch 阻擋生效。
- 測試：CLI `sa150_` 9 項（GitHub QUICK PASS 11 passed，run 53250019623）、hooks `sa150_` 31 項（GitHub QUICK PASS 35 passed，run 53250531928）、`d201_hook_events` 本機 `cargo test` 9 passed（GitHub runner `/dev/null` git 鎖定故障，多次 cancelled，非代碼缺陷）。
- `module_lint.py`：MODULE-LINT OK；本地 `quick_test check oh-my-moda-cli`：QUICK PASS。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform。

**暫緩合併：** lead 審查不通過，見 SA-150-swe-20263041.md 最後一節（2027-01-02）
