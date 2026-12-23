**Task ID:** D-148
**PR:** #673 https://github.com/wusung/oh-my-moda/pull/673
**分支：** D-148-swe-20262281
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-148-swe-20262281
**Head：** defead7ef151fab81a0dc1e9fc59902033ee91cc
**標題：** D-148: 檔案路徑的權限規則改以實際檔案比對
**開立：** task_pr.py 2026-12-23 08:26:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
檔案路徑的權限規則改以實際檔案比對，不再比對模型寫的字串（REQ-298 階段 A）。修正前，deny `Read(secret.txt)` 換個寫法（`./`、絕對路徑、`..`）或改用 Grep、Glob、`fs` 就能繞過。

- Task ID：D-148
- 分支：`D-148-swe-20262281`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-148-swe-20262281`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-148-swe-20262281.md`（逐條 AC 對應與規格選擇在 Reply）

`git log --oneline main..HEAD`：

```
defead7ef D-148: 併入 main（SA-172、D-065、D-174），兩種搜尋過濾並存，safe mode 也顯示路徑規則警告
113f55efb Merge branch 'main' into D-148-swe-20262281
e510f77d1 Merge branch 'main' into D-148-swe-20262281
5a579ae28 Merge branch 'main' into D-148-swe-20262281
e4cb1eb05 D-148: 檔案路徑的權限規則改以實際檔案比對（REQ-298 階段 A）
```

## 改動與原因

- `oh-my-moda-config/src/path_rules/`（新增）：規則解析、路徑正規化、比對、舊字串比對、受保護路徑與警告。deny、ask、allow 共用；舊字串比對只給 deny 與 ask。
- `oh-my-moda-agent/src/tool/file_access.rs`（新增）：每個工具自己宣告存取的路徑與類別。內建工具有路徑參數卻沒宣告時，測試會失敗。
- `oh-my-moda-agent/src/loop_/file_gate.rs`（新增）：路徑只在判定時正規化一次，工具用同一個路徑執行。核准時參數被改寫的話，會重新檢查 deny。
- `tool/{grep,glob,fs}.rs`：開檔前先略過被 deny 的檔案。
- `loop_/block_gate.rs`：讓 SA-172 的工作目錄圍欄與 deny 過濾套在同一次執行上，兩者都保留。
- `cli/src/setup.rs`：設定相對規則的起點，並在啟動時警告只比對文字的規則；safe mode 也適用。
- `docs/usage.md`：新增「檔案路徑的權限規則」一節。
- `scripts/module-baseline.json`：下修。

沒有修改既有測試檔。

## 行為變更

- `Read(路徑)`、`Edit(路徑)` 的 deny 與 ask 適用同一檔案的所有寫法，以及 Write、Grep、Glob、`fs`。
- allow `Edit(路徑)` 也放行 Write；allow `Write(路徑)` 不再生效，請改用 `Edit(路徑)`。
- allow 的 `*` 不再跨越 `/`；只有檔名的規則比對任何深度。
- deny、ask 的 `Read(**)`、`Read(*secret.txt)` 等相對規則只涵蓋起始目錄與附加目錄，**不再擋其他位置的檔案**。
  - 擋任何位置的某個檔名：`Read(//**/檔名)`。
  - 停用 Read 工具：`Read`（不擋 Grep、Glob）；連 Grep、Glob 一起擋：`Read(//**)`。
  - `Edit` 的相對規則同樣改變。擋任何位置的編輯請用 `Edit(//**)`，因為只寫 `Edit` 不擋 Write。
- `Write(path)`、單一斜線絕對路徑、含 `..` 的 deny 與 ask 照舊生效，但啟動時會警告並建議新寫法。
- 規則不分大小寫。在 Linux 上，allow `Edit(X.txt)` 也會放行 `x.txt`。

## 階段 B、D 完成前的限制

- **符號連結（階段 B，SA-321）**：還不解析連結，經由連結仍可讀寫被 deny 的檔案。allow `Edit(src/**)` 現在也放行 Write，所以 `src/` 內若有指向外部的連結，寫入會被放行。
- **Bash 指令（階段 D，SA-323）**：`cat secret.txt` 之類的指令仍可讀到被 deny 的檔案。

## 驗收條件

AC-298-01～22 與 NFR-298-01～05。

- AC-01～21：`d148_deny_tables`、`d148_rules`、`d148_allow` 全數通過。修正前 AC-01～06 全部失敗。
- AC-22：沒有規則時，新舊執行檔在六種模式、23 個呼叫的結果相同，只有 `~/` 開始會展開（FR-298-01 的要求）。
- NFR-298-03：102 條規則單次判定 326 µs（release）。

## 本機測試

- `cargo test --workspace --no-fail-fast`：2619 passed、5 failed。5 項都在 `d052_mcp_session_load`，是 main 的已知問題，由已合入的 #672 修正；本分支沒有另外修改。
- `cargo check --workspace --tests`：通過。`module_lint.py`：`MODULE-LINT OK 659`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #673 fd2c830f0159f3abb649721529bf34154c1594c3（pr_merge.py）
