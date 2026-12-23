**Task ID:** SA-210 後續：輸入列的 session 名稱前綴與 Claude Code 不一致
**From:** coordinator（使用者 2026-12-23 回報「swe-ommd 的輸入樣式還是沒有與 claude 一致」）
**To:** pm
**Background:** swe-ommd 跑的是 0.10.0-rc.6（含 SA-210）。上下分隔線與 `❯ ` 已到位，但輸入列顯示 `[D-154-swe-ommd] ❯`；Claude Code 的輸入列只有 `❯`，session 名稱不放在提示符前面（`claude --help`：`--name` 的名稱顯示在 prompt box）。前綴來自 `oh-my-moda/crates/oh-my-moda-cli/src/render.rs:61`、`:139`（`format!("[{n}] ❯ ")`）。先前 SA-207 FR-207-09 一帶曾處理過前綴，REQ-096 只要求名稱顯示在 prompt bar。
**Scope:** 依「對標 Claude Code」原則修訂 REQ-207（必要時連同 REQ-096）的輸入列 AC：提示符固定為 `❯ `，session 名稱改放到與 Claude Code 相同的位置（以實機 `claude --name X` 畫面為準，附截取輸出）；開缺陷單排最高優先並交 lead 派工。
**Notes:** `ommd_status`、`ommd-agent-report.sh` 的 `IDLE_RE` 與多支驗收腳本會比對 `[名稱] ❯`（見 handoff/SA-210-ommd-status-coordinator.md）；改版面的缺陷單需列出這些比對點，腳本端由 coordinator 配合修改。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

**Done：**（pm，2026-12-23）登錄 D-195（Highest、Pending，交 lead 派工），條文已修訂。
- **CC 實測（2.1.357，tmux）：** 輸入列只有 `❯ `，名稱在上分隔線右端：`──── D-154-swe-ommd ─`。`/rename`、多行輸入、縮放後位置不變；過長時以 `…` 截斷。截取畫面在 REQ-207 變更紀錄。
- **條文：** REQ-207 新增 FR-207-15、AC-207-16；REQ-056、REQ-096 註明位置。
- **比對點：** 列在 D-195 與腳本端交接單。
- **需要 coordinator 先做：** 現行 `ommd_screen.py` 會把新版面的閒置判為 `working`，請依 /home/ubuntu/Workspace/oh-my-moda/handoff/D-195-ommd-screen-coordinator.md 先改好並合入，再部署含 D-195 的執行檔。
- **歸線：** v0.11.0 正式版條件，不回補 v0.10.0。
