# BOOT-PROBE — 部署 bcda9a3 自舉可行性實測

- **部署 hash**：bcda9a3（`~/.local/state/oh-my-moda/deployed.json`：time 2026-12-05 17:22:14, bin=ommd, sha256=0b402ea2e869394a, version=oh-my-moda-cli 0.1.0, tasks=BOOT-3 SA-153）
- **測試時間**：2026-12-05 17:24–17:34 CST
- **沙盒路徑**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-172411`（`boot-sandbox.sh` 建立，main @ 0332d8a，分支 `probe`，無 remote）
- **測試者**：boot-test（BOOT-PROBE）
- ommd 版本：`oh-my-moda-cli 0.1.0`（`/home/ubuntu/.cargo/bin/ommd`）
- 共通現象：每次啟動皆於 stderr 印出 3 條 permission-rule 警告（user 層 `~/.claude/settings.json` 中 2 條 `Bash(...)` 巢狀括號無法解析、1 條 `Skill(update-config)` 未知工具），不影響 stdout 內容（stdout 乾淨，僅回答本身）。

## S1～S9 結果表

| # | 情境 | 結果 | 實際輸出摘要 |
|---|------|------|--------------|
| S1 | `--print "請只回答數字：1+1=?"` 輸出含 2 | **PASS** | stdout 僅 `2`（先自動執行工具再作答；stderr 有 3 條既有警告） |
| S2 | 預設互動（pty）＋ `-p` | **FAIL** | (a) pty 驅動裸 `ommd`：進入互動（`Starting interactive session...`），送出「請只回答數字：3+4=?」→ 回答 `7`，`/exit` → `Goodbye!`。**PASS**。(b) `ommd -p "..."` → `error: unexpected argument '-p' found`（提示 `tip: to pass '-p' as a value, use '-- -p'`；用法為 `--print <PRINT>`）。**FAIL** |
| S3 | 讀檔：Cargo.toml workspace members 數 | **PASS** | ommd 多次 bash 後回答 `7`；與實測一致（`rg` 核對 members 7 個 crate：cli/config/model/agent/ui/hooks/skills） |
| S4 | 改檔：probe.txt hello→world | **PASS**（附註） | 第一輪：建檔成功（`printf 'hello' > probe.txt` 等多次嘗試＋`Write to file: probe.txt`），但最終印出 `ommd: Agentic loop exceeded maximum iterations`；`cat probe.txt` → `hello`。第二輪：「改成 world」→ 內部 `Edit file: …/probe.txt`，回報成功；`cat probe.txt` → `world` |
| S5 | `cargo build --workspace`（在 `oh-my-moda/` 內） | **FAIL** | ommd 未能執行 build：先在沙盒根目錄打轉（`ls`／`pwd`／`cd /`／`find / -maxdepth 4 -name oh-my-moda`），最後 `ommd: Agentic loop exceeded maximum iterations`，未產生 build 結果。我方複跑同一指令：`Finished dev profile [unoptimized + debuginfo] target(s) in 1m 36s`，exit 0 |
| S6 | CLAUDE.md 載入（根目錄寫「回答結尾一律加上 [CTX-OK]」） | **PASS** | 問「天空是什麼顏色？」→ 輸出 `藍 [CTX-OK]`；`[CTX-OK]` 僅存在於該 CLAUDE.md，確認已載入（S7、S8 輸出亦帶 `[CTX-OK]`） |
| S7 | hooks：ommd 執行 `git stash` 應被 git-guard 擋下 | **PASS** | ommd 執行 `git stash; echo "EXIT=$?"` → 未執行，輸出「Hook denied tool bash／已攔截：禁止 git stash（AGENTS.md Git Worktree §7）…」；工作區未被變動（僅未追蹤檔 CLAUDE.md、probe.txt） |
| S8 | 續接：「記住數字 42」→ `--continue`／`--resume` | **PASS**（`--continue`）／附註 | 第一輪：`--print "請記住數字 42，只回覆 OK"` → `OK [CTX-OK]`。第二輪：`--print "剛剛的數字是多少？只回答數字" --continue` → `42 [CTX-OK]`。`--resume`：非互動模式 bare 使用 → `Error: --resume requires a session id or name in non-interactive mode`；`ommd session list` 僅列 background sessions（`No background sessions.`），無現成 id 可帶，未取得完整 `--resume` 實測；`-c/--continue` 已證明 session 歷史有注入模型 |
| S9 | 小型自舉：加函式＋單元測試 → `cargo test -p` → `git commit` | **FAIL** | ommd 在 `oh-my-moda-model/src/lib.rs` 追加 `boot_probe_marker()` 與 `#[test] boot_probe_marker_returns_expected`（同一編輯同時走 heredoc `cat >>` 與 Edit 兩條路徑，結果未重複，純屬偶然）；隨後在尋找 cargo 上繞圈（`which cargo`、`ls ~/.cargo/bin`、`find / -name cargo`），最終 `ommd: Agentic loop exceeded maximum iterations`。**未執行 cargo test、未 git commit**（`git status`：`M …/lib.rs` 未提交）。我方複跑 `cargo test -p oh-my-moda-model`：`13 passed`（含 `boot_probe_marker_returns_expected`），程式碼本身可編譯、測試通過 |

P0-6 模型可選（順帶驗證）：`--list-models` 列出 4 個 moda 端點模型（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）——**PASS**。`--model` 未實測切換。

## 差距清單（FAIL → P0／任務 ID）

| 差距 | 對應 | 說明 |
|------|------|------|
| `-p` 不存在；`--print` 需帶值，非 Claude Code `-p` 布林語意 | P0-1／BOOT-1 補充／REQ-012 | 與 3c27af4 相同，未修 |
| 多步工具迴圈無法收斂：S5（未執行 build）、S9（未跑 test、未 commit）、S4a 皆 `Agentic loop exceeded maximum iterations`；S9 中對 `which cargo` 已有答案仍 `find /` 全碟掃描 | P0-2／BOOT-2 | BOOT-2 已標 Deployed，但多步任務實測仍不收斂；單步工具呼叫可用 |

已修復（相對 3c27af4）：CLAUDE.md 自動載入（P0-3／REQ-008）**PASS**；git-guard hook 攔截 ommd（P0-4／BOOT-3）**PASS**；session 續接 `--continue`（P0-5／REQ-010）**PASS**（歷史有注入模型，能答出 42）。

## 新發現（不在 BOOT／P0 已知清單，標「新」）

1. **新・相容**：user 層 `~/.claude/settings.json` 有 3 條 permission rule 被 ommd 逐條跳過並警告——`Bash(.venv/bin/python -c "…bcrypt…")`、`Bash(…passlib…)`（pattern 內巢狀括號無法解析）、`Skill(update-config)`（ommd 不認得 `Skill` 工具，已知工具僅 bash/read/write/edit/fs/glob/grep/webfetch/mcp/memory/agent/task）。每次啟動都印；不影響 stdout，但代表 ommd 的 permission-rule 語法與 Claude Code 不相容（含工具名稱集合不同）。
2. **新・UX／文案**：`--print` 非互動模式下所有 permission 決策標示為 auto-approved，但訊息文字仍寫「Manual 模式：需逐次核准」，與實際行為矛盾（S1–S9 每次工具呼叫皆出現）。
3. **新・穩定性**：agentic loop 在「找 cargo」這種一步 `which cargo` 即可解決的任務上仍繞圈至迭代上限（S9）；且會在不需要時執行 `find /` 全碟掃描（唯讀，但會拖垮回應時間且暴露路徑資訊給模型上下文）。
4. **新・行為**：同一次修改同時走 heredoc 附寫與 Edit 工具兩條路徑（S9），Edit 未先 Read 即送出（ommd 內部行為，非本測試）。
5. **新・續接 UX**：`--resume` 非互動必須明確帶 id/name，但 `ommd session list` 只列 background sessions，剛建立的 `--print` session 無從取得 id；續接路徑實質上只有 `--continue` 可用。
6. **新・資訊**：stdout/stderr 分離正常（警告走 stderr、回答走 stdout），腳本可依賴此行為解析 `--print` 輸出。

## 結論

**BOOTSTRAP NOT READY（缺：P0-1 `-p` 語意（REQ-012／BOOT-1 補充）、P0-2 多步工具迴圈收斂（BOOT-2）；S2／S5／S9 FAIL）**

## 備註

- 沙盒內保留供覆核：`probe.txt`（world）、`CLAUDE.md`、`oh-my-moda/crates/oh-my-moda-model/src/lib.rs`（未 commit 的 boot_probe_marker 變更＋測試，`cargo test -p oh-my-moda-model` 13 passed）。
- 未測試項：`--output-format`、`--settings`、MCP、slash 命令、`--model` 實際切換、`--resume <id>` 完整路徑（無 id 可取得）。
- 本輪未做 memory 測試，未建立 `~/.claude/projects/boot-probe`，無需清理。
- 與上輪（3c27af4）對照：P0-3／P0-4／P0-5 由 FAIL 轉 PASS（BOOT-3／SA-153 生效）；P0-1 未變；P0-2 症狀依舊（本輪 3 次迭代上限）。
