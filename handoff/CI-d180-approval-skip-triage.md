**Task ID:** CI-d180-approval-skip（偶發 CI 失敗，疑似核准詢問被略過）
**From:** coordinator（wD:p12）
**To:** triage（wD:pF8）
**優先序：** 判讀優先；若確認是產品偶發跳過核准，屬安全相關。

**Background：**
- PR #773（pr/pump-perf-2，只改 scripts/、.claude/）的 CI run 51541489119（head d0b66f1fe，pull_request）`oh-my-moda-cli::d180_prompt_spoof ordinary_commands_look_the_same` FAIL：`crates/oh-my-moda-cli/tests/d180_prompt_spoof.rs:195` 等不到 `"\r\nAllow this action? [y/n]: "`（30.3s 逾時）。pr-land 判 NEWFAIL（base run 51534417269）。
- 失敗輸出顯示 manual mode（`⏸ manual mode on`）下 stub 模型要求 `Bash(echo ✅ é)`，畫面直接出現 `⎿  ✅ é` 與 `● END`、`✻ Climbed for 0s`，**沒有出現核准詢問就執行了**。不是單純畫面慢。
- 同時段 main CI run 51542448845（9790eaf80）success；PR 已合入 main 重推（head 56ad21660）觸發新 CI。
- 過去提到此測試的單：handoff/D-180-swe-20262288.md、handoff/D-184-swe-20262305.md。

**請 triage：**
1. 以 run 51541489119 的 log 判讀：是測試競態（例如 stub／設定載入時序讓該命令被 allow 清單放行），還是產品在 manual 模式偶發不詢問就執行 Bash。
2. 依結論裁決：測試修正或產品缺陷登錄（PM／lead），裁決寫在本單 Reply。
3. 若判產品缺陷，評估是否擋 v0.11.0。

## Reply
