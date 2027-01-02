**Task ID:** SA-150
**PR:** #1231 https://github.com/wusung/oh-my-moda/pull/1231
**分支：** SA-150-swe-20263041
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041
**Head：** 246c3fe685a8e89276084273620cc36601357e31
**標題：** SA-150: PreModelSwitch／PostModelSwitch hook 事件（PR 1，重推）
**開立：** task_pr.py 2027-01-02 11:27:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-150

## Branch
SA-150-swe-20263041

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041

## 修正內容與原因
PR #1231 檢查未過，lead 重審 8 項修正，全部已完成：

1. **pre_model_switch.rs judge()**：empty stdout 視為 success（onFailure:block 亦不阻擋）；頂層 decision 無效（如 `"deny"`）時 onFailure:block → verdict_block，否則 verdict_unset。新增 `verdict_unset`、`verdict_block`、`Decided.top_decision_invalid`、`top_level` 回傳 `(Option<PreModelSwitchDecision>, bool)`。
2. **model_command.rs**：`run_post_model_switch` 回傳 `PostModelSwitchOutcome`；system_messages 印 stdout、failures 印 stderr；additionalContext 以 `hold_prompt_contexts(PromptContext{plain:false,text})` 交給 agent，進入下一個請求。
3. **同一模型不觸發 hook**：`switch_model_with_hooks` 中 `name == from_model` 直接 return，不觸發 Pre/PostModelSwitch。
4. **session_id**：`/model` 呼叫 `model_command::run(..., current.id.as_ref())`（原 `active_session.as_ref()`），/resume/clear 後為新鮮會話代號（NFR-141-07）。
5. **Hooks 來源**：加入 `.with_agent(a.agent_hooks())`，代理定義的 PreModelSwitch 與設定檔／外掛 hook 同一執行端（SA-392）。
6. **測試**：新增 `sa150_model_same_model_does_not_trigger_hook`、`sa150_model_post_additional_context_reaches_next_request`、`sa150_model_agent_hook_blocks_switch`；以及 hooks 單元測試 `sa150_empty_output_is_success_even_on_failure_block`、`sa150_invalid_top_level_decision_blocks_when_on_failure_block`。
7. **docs/notes/swe/SA-150.md**：補上 2027-01-02 swe-20263061 節（結果／根因／教訓）。

## commits (main..HEAD)

**暫緩合併：** lead 審查不通過，見 SA-150-swe-20263041.md 最後一節（2027-01-02）
