**Task ID:** SA-046
**From:** swe-64
**To:** platform
**Assignee:** platform (wD:pZ)
**Type:** Release

## main hash

`97b9460`（`SA-046: add --prompt-suggestions option with minimal static suggestions`，ff-only merge，基底 548956e（含 SA-049 @ 548956e / a5e5b25））

## 變更摘要

- `omd` CLI 新增 `--prompt-suggestions [true|false]`，預設 `true`（對應 REQ-046-prompt-suggestions）。
- 互動模式（`--interactive`）輸入提示前，顯示靜態建議清單（`/help`、`/exit`、`/clear`、`/config` 及常見問題）；`--prompt-suggestions false` 關閉。
- `print` 模式無互動式輸入層，行為不變；`Agent::prompt_suggestions` 欄位控制建議開關。
- 最小可行設計：建議為靜態清單，未依上下文動態調整（FR-046-03 部分符合）；鍵盤快捷鍵（AC-046-04）因架構無互動式輸入層未實作（QA 報告已如實標 FAIL）。
- 本次變更未觸碰 main 上的 memory 相關程式碼（memory.rs / memory_tool_test.rs）。

## 測試／QA 報告

- 測試：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-046.md`（AC-046-01/02 PASS；AC-046-03 部分符合；AC-046-04 FAIL（架構限制））
- QA 自審：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-046.md`
- rebase 後重跑：`cargo build --workspace` OK；`cargo test --workspace` 全數 ok（1 個 startup_test 依原樣 ignored）

## 請執行

```
bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-046
```

**備註：** 部署會將 main 上的完整內容（含 SA-047/SA-049 的變更）一起帶入。部署後請回報 `DEPLOY PASS/FAIL`。

**說明：** 主樹中原有 swe-62 撰寫的 `SA-046-release.md`（內容為誤派至 SA-046 的 auto-memory 功能、引用 f8af499），已更名保存為 `handoff/SA-046-release-swe-62-stale.md`，內容不適用本次 release。
