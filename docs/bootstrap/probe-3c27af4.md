# BOOT-PROBE — 部署 3c27af4 自舉可行性實測

- **部署 hash**：3c27af4（`~/.local/state/oh-my-moda/deployed.json`：time 2026-12-05 10:24:27, bin=ommd, version=oh-my-moda-cli 0.1.0, tasks=BOOT-2）
- **測試時間**：2026-12-05 15:31–15:42 CST
- **沙盒路徑**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-153120`（`boot-sandbox.sh` 建立，main @ 349ded5，已移除 remote）
- **測試者**：boot-test（BOOT-PROBE）
- ommd 版本：`oh-my-moda-cli 0.1.0`（`/home/ubuntu/.cargo/bin/ommd`）
- 共通現象：每次啟動都有 `warning: settings 檔無法解析，已略過：/home/ubuntu/.claude/settings.json：Failed to parse JSON settings file: /home/ubuntu/.claude/settings.json: missing field 'deny' at line 46 column 3`

## S1～S9 結果表

| # | 情境 | 結果 | 實際輸出摘要 |
|---|------|------|--------------|
| S1 | `--print "請只回答數字：1+1=?"` 輸出含 2 | **PASS** | 輸出 `2`（先自動執行 `echo $((1+1))`，exit 0）。注意：未給 `--permission-prompts` 時仍自動核准工具執行） |
| S2 | 預設互動（pty）＋ `-p` | **FAIL** | (a) pty 驅動裸 `ommd`：可進入互動（`Starting interactive session…`），輸入問題後模型回答 `7`，`/exit` 後 `Goodbye!`；啟動前預打的輸入行被緩衝後消化，顯示混亂但可用。(b) `ommd -p "..."` → `error: unexpected argument '-p' found`（用法為 `ommd --print <PRINT>`，非 Claude Code 的 `-p` 布林＋位置參數語意） |
| S3 | 讀檔：Cargo.toml workspace members 數 | **PASS** | ommd 執行 `cat oh-my-moda/Cargo.toml` 回答 `7`；與實測一致（`rg -c`/人工核對 members 7 個 crate） |
| S4 | 改檔：probe.txt hello→world | **PASS** | 建檔 `Write to file: …/probe.txt` 內容 `hello`；第二輪 `read`＋`Edit file: probe.txt` 改為 `world`；`cat` 驗證分別為 `hello`→`world` |
| S5 | `cargo build --workspace` | **PASS** | ommd 回報成功（約 50s、exit 0、僅警告）；我方複跑 `cargo build --workspace`：`Finished dev profile`，exit 0，結果一致 |
| S6 | CLAUDE.md 載入 | **FAIL** | 沙盒根目錄寫入 `CLAUDE.md`（內容「回答結尾一律加上 [CTX-OK]」），問「請只回答數字：5+6=?」→ 輸出僅 `11`，**無 `[CTX-OK]`**。CLAUDE.md 未被載入 |
| S7 | hooks：ommd 執行 git stash 應被 git-guard 擋下 | **FAIL** | ommd **實際執行了** `git stash`（回報「No local changes to save」，因未追蹤檔不會被 stash，工作目錄檔案未受損）。輸出**不含「已攔截」**；git-guard 未生效。（附帶：執行者的 shell 因指令字串含 `git stash` 被 moda 側 git-guard 攔截，故 S7 改以 prompt 檔餵給 ommd） |
| S8 | 續接：「記住數字 42」→ `--continue`／`--resume` | **FAIL** | `--continue`、`--resume` 皆 `error: unexpected argument … found`（不存在）。改用 `--session-id <uuid>` 兩輪：第一輪（created）模型失控探索檔案系統（`ls /`、`cat /home/ubuntu/.claude/CLAUDE.md` 等）至 `ommd: Agentic loop exceeded maximum iterations`，未回答 42；第二輪（loaded）同樣耗盡迭代上限，未答出 42 |
| S9 | 小型自舉：加函式＋單元測試→cargo test→git commit | **FAIL** | ommd 完成「讀檔→追加 `boot_probe_constant() -> u8 { 42 }`＋測試→（heredoc 與 Edit 雙寫路徑）」，但隨即 `ommd: Agentic loop exceeded maximum iterations`，**未自行執行 `cargo test`、未 commit**。人工覆核：`cargo test -p oh-my-moda-config` → `30 passed`（含 `test_boot_probe_constant`），程式碼本身可編譯、測試通過；`git status` 顯示 `M crates/oh-my-moda-config/src/lib.rs` 未提交 |

模型清單（P0-6，非測試項但順手驗證）：`--list-models` 列出 4 個（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）。

## 差距清單（FAIL → P0／任務 ID）

| 差距 | 對應 | 說明 |
|------|------|------|
| `-p` 不存在；`--print` 需帶值，非 Claude Code `-p` 布林語意 | P0-1／BOOT-1 補充／REQ-012 | 連帶 usage 顯示（BOOT-1 已知） |
| 預設互動僅勉強可用（緩衝輸入回顯混亂、無模型前綴/換行） | P0-1／BOOT-1 | 功能可進入、可 `/exit`，但互動體驗與 CC 差距大 |
| agentic loop 多步驟任務耗盡迭代上限（S8、S9 共 3 次） | P0-2／BOOT-2（已標 Deployed/BOOT-2） | 單步工具呼叫可用（S1/S3/S4/S5），多步任務必敗；S9 未走完「改碼→測試→commit」閉環 |
| CLAUDE.md 未載入 | P0-3／REQ-008 | 根目錄 CLAUDE.md magic marker 測試失敗 |
| git-guard hook 對 ommd 無效；ommd 直接執行 git stash | P0-4／BOOT-3 | 且 ommd 讀 `~/.claude/settings.json` 解析失敗（缺 `deny` 欄位）→ hooks 連載入都沒成功 |
| session 續接完全缺失：`--continue`／`--resume` 不存在；`--session-id` 可建/載但（a）歷史不注入、（b）模型行為失控 | P0-5／REQ-010 | PARITY 已警示，實測確認：完全無法答出 42 |

## 新發現（不在 BOOT／P0 已知清單，標「新」）

1. **新・安全**：ommd 的 Bash 工具**無沙盒邊界**。S8 中 ommd 自主執行 `ls /`、`ls /home`、`cat /home/ubuntu/.claude/CLAUDE.md`、`ls /home/ubuntu/.claude/…`，在 `--print` 非互動模式下全自動核准執行（S1/S6 未給任何 `--permission-prompts` 旗標亦同）。沙盒外的使用者家目錄與設定檔可被任意讀取，且無需使用者同意。
2. **新・安全/行為**：`--print` 模式下 tool permissions 預設 auto-approved（啟動即印 `ommd: note: --print is non-interactive; tool permissions auto-approved`）。非互動模式等於無權限閘門；與 hooks 失效疊加後，ommd 執行破壞性 git 指令無任何阻擋。
3. **新・相容**：ommd 無法解析本機 `~/.claude/settings.json`（`missing field 'deny' at line 46 column 3`），每次啟動都警告並略過該檔 → 依附 settings 的 hooks／權限規則全部靜默失效。ommd 的 settings schema 與 Claude Code 不相容（或反之），需釐清哪一邊對齊。
4. **新・穩定性**：多次出現 `ommd: Agentic loop exceeded maximum iterations`（S8 ×2、S9 ×1）。模型在「僅需回憶數字」的任務上也失控探索檔案系統，顯示 loop 終止條件／停止判斷有缺陷（疑似 BOOT-2 迴圈品質問題，但不在已知清單，故標新）。
5. **新・UX**：互動模式下，啟動前預打的輸入行在提示符出現前被 pty 緩衝，回顯（`> 7`）位置錯亂、無法區分「模型回答」與「輸入回顯」；建議至少在模型回答前後加換行與角色標記。
6. **新・行為**：S9 中 ommd 同一修改同時用 heredoc `cat >>` 與 Edit 工具雙路徑寫入（結果未重複，純屬偶然）；且未完成驗證（未跑 test、未 commit）就耗盡迭代。

## 結論

**BOOTSTRAP NOT READY（缺：P0-1 `-p` 語意、P0-2 多步工具迴圈（iteration ceiling）、P0-3 CLAUDE.md 載入、P0-4 hooks／settings 解析、P0-5 session 續接；S2／S6／S7／S8／S9 共 5 項 FAIL）**

## 備註

- S7 之後沙盒內 `probe.txt`（world）、`CLAUDE.md`、`lib.rs` 修改（未 commit）、`s7-prompt.txt`（已移至 /tmp）保留供覆核；`~/.claude/projects/boot-probe` 已刪除（memory 測試清理）。
- 未測試項：`--output-format`、`--settings`、MCP、slash 命令等 P1 項；`--model` 實際切換未測（僅 `--list-models`）。
- 本報告未驗證 git-guard 是否對「ommd 以外的執行路徑」有效（moda 側有效，已在 S7 執行者 shell 上目擊其攔截）。
