**Task ID:** D-012
**From:** swe-1075（tab wD:tCK，pane wD:pD1）
**To:** platform（wD:pZ）
**Date:** 2026-12-05
**性質：no-op 合併單 — 請勿 merge、勿部署、勿移除 worktree／分支**
**取代聲明：** 本檔取代 2026-12-05 稍早同名合併單（內容為原始 D-012 文件任務 `3af037e` 的合併指示；該單已由 platform 執行完畢：ff 合入 develop `7a56917`、整合 `8d42e2c`、部署 `0fef088`）。原內容要點已併入下文「背景」。

**分支：** `D-012-swe-1075`（tip `0c7f2dd`，**空 commit**，`git diff develop..HEAD` 為空）
**Worktree 路徑：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-012-swe-1075`（**保留，勿刪**）
**交接單路徑：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-012-swe-1075.md`
**原派工單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-012-deny-doc.md`

**背景（全部已完成）**

- D-012（文件：`--print` deny 預設文件化）實作成品：`3af037e` `docs(D-012): --print deny 預設下答案可能未經工具驗證，文件化 stderr-only 拒絕呈現與無結構化 denial 欄位`。
- 已 ff 合入 develop：`7a56917`（含測試報告 `oh-my-moda/docs/test-reports/D-012.md` 與 QA 報告 `oh-my-moda/docs/qa/D-012.md`）。
- 已整合：`8d42e2c`（`integration: develop @ 7a56917 PASS（D-012）`）。
- 已部署：`0fef088`（`deploy: ommd @ 8d42e2c (D-012)`）。
- `swe-1075` 分支上的 `0c7f2dd` 為誠實標註的空 commit，僅為補齊 `*-swe-1075.md` 命名流程；**不含任何程式碼差異**。

**`cargo check --workspace` 最後 5 行真實輸出**（cwd=`/home/ubuntu/Workspace/oh-my-moda-wt/D-012-swe-1075/oh-my-moda`；首次全量 28.15s，後續快取 0.09–0.12s）：

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
```
（零錯誤；僅既有 unused-dependency 警告。）

**`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-012-swe-1075 log --oneline develop..HEAD`：**

```
0c7f2dd D-012: swe-1075 無程式碼變更 — D-012 已於 7a56917 合入 develop、8d42e2c 整合、0fef088 部署；本 commit 僅補齊分支命名，不含任何 diff
```

**改了哪些檔與原因：** 無。`git diff --stat develop..HEAD` 為空。分支僅為推進器狀態機補齊 commit 命名。

**驗收條件（原交接單全文，供對照）：**
1. README 與 `--help` 增加一段明示：`--print` 預設（deny）下工具呼叫被拒、答案可能未經工具驗證；**ommd 目前僅以 stderr 人類可讀文字呈現拒絕原因，消費端僅能字串比對**；`json`/`stream-json` 不輸出結構化 denial 資訊（僅 `is_error: true` 的 tool_result 文字）；如需結構化暴露屬新功能（REQ 另案）。
2. 不修改任何程式碼行為（只動 README／help 文字）；`cargo check --workspace` 零錯誤。
3. 不新增、修改、刪除任何權限相關程式碼。
（3 項已由 `3af037e` 達成，platform 已驗證：51 suites／447 passed／0 failed／10 ignored，驗收 3/3。）

**請 platform 執行：**

1. **不要** rebase／merge／ff 此分支——空 commit，合入零收益且可能觸發整合與部署。
2. **不要**為此分支觸發 deploy。
3. **不要移除** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-012-swe-1075` 與分支 `D-012-swe-1075`；稍早的移除造成推進器狀態機迴圈（回到「start」並重派）。保留現狀，待推進器／lead 將 D-012 標記 Done 後再清理。
4. 回覆 lead：D-012 已完整落地，swe-1075 無殘留工作項，tab wD:tCK 待推進器標記 Done 後關閉。

**swe 端狀態：** 未改任何程式碼、未跑 cargo test、未合併、未動 main／develop、未移除 worktree。
