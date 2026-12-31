**Task ID:** SA-365
**PR:** #1060 https://github.com/wusung/oh-my-moda/pull/1060
**分支：** SA-365-swe-20262710
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262710
**Head：** eb3d1c722183fc242a5224790639f26056253f36
**標題：** 會話中可換自訂供應商，並檢查模型、管控與計價
**開立：** task_pr.py 2026-12-31 09:01:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-365（REQ-323 第 1b 批）：對話可以使用設定檔定義的 Chat Completions 供應商，並能在會話中換供應商。

**改動**
- 模型檢查與清單：使用前確認模型存在（先看設定的 `models`，沒有寫才查供應商的 `/models`）；`ommd --list-models` 與互動 `/model` 列出 moda 與各供應商的模型。
- 換供應商：`/model <供應商>/<模型>` 可在會話中切換，失敗時維持原模型；`fallbackModel` 可以跨供應商，送出前說明新的去向。換到其他供應商時不送出 moda 的思考簽章；換回 moda 時整理工具呼叫 id，會話檔保留原值。
- 恢復會話：以 `--agent` 執行的會話，代理與供應商都已移除時報錯並提示 `--model`，不再把該模型名稱送往 moda。會話紀錄新增選填欄位 `agent_provider`，舊紀錄可照常讀取。
- 管控與計價：`availableModels`、`deniedModels` 對自訂供應商以完整名稱判定；價格只採用 `modelPricing` 中以完整名稱設定的費率，沒有設定時提醒。
- `docs/usage.md` 更新供應商一節。

沒有定義自訂供應商時行為不變。思考程度（effort）移到 SA-179；Responses API（第 2 批）尚未做，合入後 SA-365 維持 In Progress。

**測試**（GitHub Actions `quick_test.py`，在 `47b404a06` 上執行；之後只有文件、併入 main，以及 `default.rs` 一處呼叫改寫成一行）
- `oh-my-moda-cli`：`sa365_` 14 項（run 52872446700）、`d330_` 27 項（run 52872731877）、`sa035_` 55 項（run 52872997759）、`fork_session` 6 項（run 52873302210）、`d124_` 16 項（run 52873569474），全部通過
- `oh-my-moda-agent --lib`：1416 項通過（run 52873861716）

`oh-my-moda-model` 的測試在較早的 commit 上執行：`--lib` 158 項（run 52870684014）、整合 123 項（run 52870875974），全部通過。

併入 main 之後只跑 `check` 與 module_lint，完整測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1060 f4d9bc5ede8be7920a9b4fea7cf4cb638d733354（pr_merge.py）
