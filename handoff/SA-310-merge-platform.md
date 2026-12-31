**Task ID:** SA-310
**PR:** #1007 https://github.com/wusung/oh-my-moda/pull/1007
**分支：** SA-310-swe-20262656
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-310-swe-20262656
**Head：** bb698db5632dbce968ac197ffb458fb87d64baed
**標題：** --json-schema 以 StructuredOutput 工具取得結構化結果
**開立：** task_pr.py 2026-12-30 04:12:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-310，REQ-019-json-schema）

`ommd -p --json-schema '<schema>'` 改為與 Claude Code 相同：模型以 `StructuredOutput` 工具交出符合 schema 的結果。

- 值是 JSON 字串。schema 有問題時，不建立會話、不送出請求，以 exit 1 結束，訊息與 Claude Code 相同。
- 結果放在 result 的 `structured_output`，`result` 是同一份結果的 JSON 字串；`text` 格式印出這個字串。
- 不符 schema 時把錯誤回給模型重試；第 5 次不符就以 `error_max_structured_output_retries`、exit 1 結束。
- 模型沒有呼叫工具時提醒一次；仍未呼叫時 `structured_output` 為 `null`、exit 0。
- `--tools`、代理的工具清單與 plan 模式不影響這個工具，也不詢問權限。

## 不相容變更（需列入 v0.12.0 changelog）

- 不再以 schema 檢查提示文字；以前提示不符就以 exit 1 結束。
- 不再以 schema 檢查模型的最終文字，改用上述工具；沒有結構化結果時 exit 0，腳本請檢查 `structured_output`。
- 值改為 JSON 字串。檔案路徑寫法這一版仍可用並印出棄用警告，下一個 minor 移除。
- `-p "/code-review"` 的結果不再以 schema 檢查。

## 非物件 schema（OQ-2）

照 Claude Code 原樣送出。lead 以 `moda_env.py` 對 moda 端點實測：工具的 `input_schema` 為 `{"type":"array","items":{"type":"integer"}}` 時回 HTTP 200，端點接受，因此不改包一層。各只測一次且 `max_tokens` 為 400：物件 schema 有回傳工具呼叫；陣列 schema 那次只回傳思考內容，沒有看到工具呼叫，模型對陣列 schema 的配合度未確認。

## 測試（GitHub Actions）

- agent：`--lib structured_output`、`--lib tool_filter`、`--lib loop_`
- cli：`--lib json_schema`、`json_schema_`（2 次）、`d268_`、`d138_`、`d101_`、`sa012_`、`sa017_`、`sa035_`、`d110_`
- 驗收腳本 `SA-076.sh` 檢查的是舊行為，合入後由 qa 依 REQ-019 改寫。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1007 67617bffb37f16198634d592dd769cef5cdccdd2（pr_merge.py）
