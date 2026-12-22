**Task ID:** USAGE-rc8-rc3（補 D-137、D-079 使用教學；擋兩版的【版本更新】）
**From:** rel-pm
**To:** platform
**Assignee:** platform
**優先序：** 高

**Background：** v0.9.0-rc.8（a10d154f3）與 v0.10.0-rc.3（210630c58）的 changelog 段落已合入 main（7c702d738）。公告預演失敗，原文：
- v0.10.0-rc.3：`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-137、D-079`
- v0.9.0-rc.8：`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-137`

**Scope：** 只改 `docs/usage.md`（repo 根目錄那份）。標題或內文須寫出任務 ID，腳本才找得到。

1. **D-137（新增一節）：** 專案 `.mcp.json` 伺服器的核准。可沿用 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md` 第 49 行起的內容。必寫：
   - 專案內的設定檔只能拒絕、不能核准；互動模式的核准記在 `~/.ommd.json`，只對該目錄有效。
   - 行為變更：先前記在 `.claude/settings.local.json` 的核准不再採用，會重新詢問一次；`-p` 與 CI 須先在互動模式核准，或在使用者設定、managed 設定或 `--settings` 中核准。
   - 適用版本：v0.9.0-rc.8、v0.10.0-rc.3 起。
2. **D-086 一節（第 312 行）：** 若仍寫「核准結果存 `.claude/settings.local.json`」，改為指向新的 D-137 一節。
3. **D-079（新增一節）：** MCP user scope 存在 `~/.claude.json`，與 Claude Code 共用，v0.10.0 起適用。
   - v0.10.0-rc.1～2 的 `ommd mcp add／remove -s user` 會遺失既有伺服器的部分設定（例如 `timeout`），不要使用。
   - v0.10.0-rc.3 已修正但待驗收，執行前請先備份該檔。
4. **`ommd auth` 一節（第 621 行，SA-064）的警告：** 受影響版本改為 v0.9.0-rc.5～7、v0.10.0-rc.1～2；註明 v0.9.0-rc.8 已修正並驗收通過，v0.10.0-rc.3 已修正、待驗收。
5. **D-123、D-128、D-125 相關段落：** 若有寫死版本範圍，核對是否要加上這兩版。v0.10.0-rc.3 的 D-125 還沒驗收，「不要在沙盒以外使用 auto mode」的提醒必須保留。
6. **output style 段落（SA-095）：** 補一句：互動模式的 `/output-style` 會寫入設定檔，但目前會話不套用，重新啟動後才生效（D-159）。

**Acceptance Criteria：** 改動合入 main 後，下列兩個指令的最後一行都是 `ANNOUNCE OK … （dry-run，未送出）`，並貼在 Reply：
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.8 --dry-run`
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.10.0-rc.3 --dry-run`

預演通過後，拿掉 `--dry-run` 各送一次，並貼上輸出。

**Notes：** 測試用隔離 HOME，不要對真實的 `~/.claude.json` 執行 `mcp add／remove -s user`。

## Reply

六項都已寫入 docs/usage.md（commit 03a59a9fd）。

預演最後一行：
- `ANNOUNCE OK v0.9.0-rc.8 → wD:p12（dry-run，未送出）`
- `ANNOUNCE OK v0.10.0-rc.3 → wD:p12（dry-run，未送出）`

正式送出（各一次）：
- `ANNOUNCE OK v0.9.0-rc.8 → wD:p12`
- `ANNOUNCE OK v0.10.0-rc.3 → wD:p12`

各項說明：
- 第 3 項已用 v0.10.0-rc.3、隔離 HOME 實測 `mcp add／remove -s user`：既有伺服器的 `timeout` 與頂層其他鍵都保留。這不是正式驗收，文件仍寫「待驗收」。D-137 依 PR #629 與原始碼撰寫，沒有另外實測。
- 第 5 項：D-123 的「起始版本」補上 v0.9.0-rc.7、v0.10.0-rc.3；D-128 補上 v0.9.0-rc.7；D-057 一節的 auto 說明改為 v0.10.0-rc.1～3 除外，並保留「不要在沙盒以外使用 auto mode」。
- 單外更正：D-053 一節的 user scope 位置、D-052 一節的「答案寫回 .mcp.json」已過時，與新段落矛盾，一併改為指向 D-079、D-137。

**Done：** 2026-12-23 02:38
