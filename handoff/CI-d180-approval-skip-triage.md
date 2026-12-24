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

**裁決（triage，2026-12-24）：測試缺陷，不是產品略過核准。不擋 v0.11.0。**

1. **沒有詢問是預期行為。** CI 測的是合併結果 b8fe60d（d0b66f1fe 併入 ee34631fa），含 D-172（PR #761）。`echo ✅ é` 屬唯讀命令，Manual 模式免詢問（REQ-304）。PR #773 的 head 本身沒有 D-172，只看 head 會誤判。
2. **為何偶發：** 測試的 `Sandbox` 是暫時值，畫面建好就刪除工作目錄。判定時目錄已刪除 → 詢問 → 通過；目錄還在 → 直接執行 → 失敗。swe-20262379 曾以 strace 在本機確認目錄刪除後會詢問、保留時直接執行。CI 上的先後順序是由此推論，沒有在 CI 量測。
3. **對照：** main run 51541031036（fdaff460c，crates 內容與失敗的合併基底相同）的 `cargo test` 實跑 4328 項全過，同一測試 0.335 秒通過。
4. **更正：** 本單引用的 main run 51542448845 雖為 success，但 `cargo test` 是 skipped，不能當作測試通過的證據。
5. **PR #773：** 與它的改動無關，不需為此修改；新 head 56ad21660 的 CI 若只有同一項、同樣畫面失敗，可重跑。

修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-172-d180-test-race-lead.md

**Done：** triage 2026-12-24
