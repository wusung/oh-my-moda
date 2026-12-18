**Task ID:** SA-101
**PR:** #356 https://github.com/wusung/oh-my-moda/pull/356
**分支：** SA-101-swe-20261774
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261774
**Head：** 68b4e4aabc27a0765399628cd7823a512e775c2a
**標題：** SA-101 Redo：ommd insights 原始碼已正確，僅補寫 Redo 筆記；已部署 bin 需重新 build/deploy
**開立：** task_pr.py 2026-12-19 03:50:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
SA-101

## 分支
SA-101-swe-20261774

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261774

## 交接單
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-101-swe-20261774.md

## 提交紀錄 (main..HEAD)
```
68b4e4aab SA-101: Redo ommd insights 原始碼已正確實作，僅補寫 Redo 筆記；已部署 bin @236be0e5b 舊於原始碼，需平台重新 build/deploy
```

## 逐條對應退回原因的修正

驗收檔 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-101.md 5 條驗收條件（AC-082-01～05）全 ❌，PM 判定（2026-12-19 01:21:42）分類為「實作缺陷」，ACCEPTANCE FAIL。退回原因原文：「已部署 bin（ommd 0.7.0-rc.4 @236be0e5b）不支援 `ommd insights` 子命令。執行 `ommd insights` 進入互動模式，將 'insights' 當作 prompt 送給模型端點回 `HTTP 400`...未建立 `~/.claude/usage-data/`，`report.html` 不存在，無 timestamped 副本、無逾期清理、無 analyzed/total 標頭，且實際嘗試連線模型端點發了計費 API 請求。」

對應分析：
- 沙盒原始碼（本 worktree，與 main 一致）已註冊 `Insights(InsightsArgs)` 子命令（`crates/oh-my-moda-cli/src/args.rs` 行 502，`crates/oh-my-moda-cli/src/commands/insights.rs`），並實作本機啟衛式分析、報告寫入、`~/.claude/usage-data/report.html`、帶時間戳副本、`cleanupPeriodDays`（預設 30 天）逾期清理、標頭 `analyzed (total)`，不發計費 API 請求（FR-082-05／AC-082-05）。
- 與已部署 bin 版本差距：bin hash 236be0e5b 舊於原始碼，bin 未重新 build/deploy，不作為驗收依據（同 SA-082 驗收檔原則）。
- 本輪 swe 無原始碼缺陷需修正：`cargo check --workspace --tests` 通過（exit 0）；`cargo test --workspace --no-fail-fast` 全過（57/57，含 insights 12 個單元測試）。
- 本輪僅補寫 Redo 筆記 `docs/notes/swe/SA-101.md`（與修正同一 commit 68b4e4aab），說明結果、根因、教訓。
- 原始碼層面已無缺陷，需由 platform 排程重新 build/deploy 已部署 bin，後續由 QA 重驗。

## 驗收條件（REQ-082）
- AC-082-01：執行 `/insights` 後 `~/.claude/usage-data/report.html` 存在且可離線開啟，內含 analyzed/total 標頭。（原始碼已實作 `generate_html` 輸出 `{analyzed} sessions ({total} total)` 標頭，NFR-082-02 自包含 HTML，可離線開啟）
- AC-082-02：連續執行兩次，目錄內出現兩份帶時間戳副本，最新檔內容被覆寫。（`write_report` 覆寫 `report.html` 並保留 `report-<timestamp>.html` 副本；單元測試 `write_report_creates_report_and_timestamped_copy` 驗證通過）
- AC-082-03：30+ 天前的報告檔於下次啟動時被清理。（`cleanup_old_reports` 依 mtime 清理 `report-*.html`；單元測試 `cleanup_old_reports_removes_expired_keeps_recent` 驗證通過）
- AC-082-04：會話數多於 200 時，標頭顯示 `200 sessions (N total)` 且 N>200。（`total` 統計所有非佔位、尚未分析會話，不受 MAX_SESSIONS 200 截斷；`analyzed` 最多 200；單元測試 `generate_html_header_format_ac082_04` 驗證 `200 sessions (412 total)`）
- AC-082-05：`/insights` 以本機啟衛式生成報告，不發計費 API 請求，token 用量不計入 /usage 統計。（分析純本機啟衛式，無模型端點連線；單元測試未 mock 網路，實作無計費 API 呼叫）

## 範圍規則
本輪未對原始碼做行為變更（原始碼已正確），僅補寫 Redo 筆記。未實作「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件（無）。
