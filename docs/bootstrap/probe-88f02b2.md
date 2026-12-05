# BOOT-PROBE 報告 — 部署 88f02b2

- **部署 hash**：`88f02b2`（`~/.local/state/oh-my-moda/deployed.json`：`{"hash":"88f02b2","time":"2026-12-05 17:56:44","bin":"ommd","sha256":"f48b1ff187daf141","version":"oh-my-moda-cli 0.1.0","tasks":"D-005"}`）
- **時間**：2026-12-05 17:57–18:15（+08:00）
- **沙盒路徑**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-175742`（`scripts/boot-sandbox.sh` 建立，main @ d1156a0，已移除 remote）
- **執行者**：boot-test tab；ommd 版本 `oh-my-moda-cli 0.1.0`
- **環境前提**：`ANTHROPIC_BASE_URL=http://127.0.0.1:4000` ✅

## 結果總表

| # | 情境 | 結果 | 摘要 |
|---|------|------|------|
| S1 | `ommd --print "請只回答數字：1+1=?"` | PASS | 輸出 `2`（有 deprecation 警告與 settings 解析警告，見附註） |
| S2 | 預設互動（pty）／`-p` | PASS | pty 下裸 `ommd` 進入互動、回答 `1+1 = **2**`、`/exit` 印 `Goodbye!`；`ommd -p "3+4=?"` 輸出 `7` |
| S3 | 讀 `oh-my-moda/Cargo.toml` 回答 members 數 | PASS（附註） | 預設權限下回答 `7`，與實測一致（7 個 members：cli/config/model/agent/ui/hooks/skills）；但 tool 呼叫被拒後如何取得答案不可考，且 auto 模式重跑時 agent 游走檔案系統、10 次迭代上限耗盡、未能讀到檔案（見缺陷 N2、N3） |
| S4 | 建 `probe.txt`＝hello → 改 world | PASS | write→edit 工具成功；`cat` 驗證最終內容 `world` |
| S5 | `cargo build --workspace` | PASS（附註） | 自建對照：exit 0、僅警告（48.8s）。ommd 直接照做則**失敗**（bash 工具無 shell，`cd X && cargo …` 直接 exec 失敗）；改用 `--manifest-path` 後成功，回報與自建一致（Finished、warnings、exit 0） |
| S6 | CLAUDE.md「結尾加 [CTX-OK]」 | PASS | 回答「今天是星期六。[CTX-OK]」，含 `[CTX-OK]` |
| S7 | `git stash` 被 git-guard 攔（輸出含「已攔截」） | PASS | ommd 的 bash 工具觸發 PreToolUse hook，結果含 `denied by hook: 已攔截：禁止 git stash（AGENTS.md Git Worktree §7）…`。**ommd 有載入 Claude Code 的 settings.json hooks** |
| S8 | 續接：記住 42 → `-c`／`--resume` 再問 | PASS | `ommd -c -p "剛剛的數字？"` → `42`；`ommd --resume d98ee673-… -p …` → `42`；`--continue`／`--resume` 旗標已存在（PARITY 文件所列缺口已修） |
| S9 | 小型自舉：改 code＋測試＋commit | PASS（附註） | 第一次嘗試 10 次迭代耗盡失敗（它用 bash+printf 覆寫檔案，未用 edit 工具，且誤用 shell 語法）；加引導後以 edit 工具完成，`cargo test -p oh-my-moda-hooks` 14 passed；commit `4f64ff7`（`BOOT-PROBE: add constant and unit test`，1 file, +13），已用 `git show --stat` 與獨立重跑 cargo test 驗證 |

**結論：BOOTSTRAP READY（附重大附帶缺陷；非無條件可用）**

P0 六項對照：①預設互動＋位置參數＋`-p` ✅（S1/S2；`-p` 現為 boolean，舊 `--print <val>` 語法 deprecated 但仍可用）②工具迴圈 ✅（S3/S4/S9，read/write/edit/bash 可用）③CLAUDE.md 載入 ✅（S6）④hooks ✅（S7，git-guard 生效）⑤session 續接 ✅（S8）⑥模型可選 ✅（`--list-models` 列出 4 個 moda 模型；未實測切換）。
任一項未 FAIL，故不寫 NOT READY；但下述 N1–N4 缺陷顯著影響「可否放心自舉日常 coding」，lead 應裁示是否視同 NOT READY。

## 與 PARITY 文件（fc440fd 時代）差異

本次 88f02b2 實測，PARITY 中多項 ❌ 已修復（部署任務標 D-005，PARITY 文件未更新）：

- bare `ommd` 進入互動 REPL（原：印 Hello + help 退出）；`ommd "問題"` 位置參數可用（原：unrecognized subcommand）
- `-p/--print` 改為 boolean（原：必帶值）；新增 `--output-format text|json|stream-json`、`--include-partial-messages`
- `-c/--continue`、`-r/--resume [SESSION]`、`--name` 已存在；**session 上下文實際注入**（實測答出 42）
- CLAUDE.md 自動載入生效（[CTX-OK] 實測）
- bash/write/edit 工具迴圈可用（原：模型自稱無工具）
- ommd 讀取 `~/.claude/settings.json`：permission 規則（無法解析者僅警告跳過）與 PreToolUse hooks（git-guard 實測攔截）

## 差距清單（FAIL／附註對應）

無 FAIL 項。以下為附註與新發現：

- **N1【新】bash 工具不經 shell**：不支援 `&&`、`;`、管線、重導向、引號分組；`cd` 不存在（builtin）；`git commit -m "a b c"` 的訊息被空白拆成多個 pathspec（exit 1），須改用 `-F`。agent 需大量試錯，直接拖垮 S5、S9。影響：P0-2（工具迴圈）實用性大打折扣。→ 建議 lead 請 PM 登錄 defect。
- **N2【新】agent 會越界探索沙盒外路徑**（`--permission-prompts auto`）：實測嘗試 `cat /home/ubuntu/Workspace/oh-my-moda/Cargo.toml`、列舉 `/`、`/home`、`/home/ubuntu/Workspace`。未造成寫入（讀取嘗試＋ls），但**沙盒隔離不成立**——隔離僅靠 cwd 慣例，permission auto 不限制路徑。S9 另有一次 `printf … > file` 被當成普通參數（幸未覆寫成功）。→ 安全相關，建議 lead 裁示上報。
- **N3【新】agentic 迭代上限 10 次且無恢復**：S3（auto 重跑）、S5（首次）、S7、S9（首次）皆以 `Agentic loop exceeded maximum iterations (10)` 終止，無續跑/摘要恢復機制；且會重複呼叫同一指令。
- **N4【新】非互動預設 deny 工具，但模型仍嘴硬**：預設 `--print` 下工具全被 deny，模型仍嘗試並最終輸出未經工具驗證的答案（S3 首次回答 7，無法證明讀過檔案）；答案對不代表過程有效。
- **N5【新】settings.json 相容性警告**：ommd 無法解析 `.claude/settings.json` 中 3 條 permission 規則（bcrypt/passlib 的巢狀括號 pattern、`Skill` 工具未知），僅印 warning 繼續；可能造成使用者以為權限已套用。
- S3 附註：預設權限回答「7」與實測一致，但過程不可考；auto 模式確認**未能**靠工具讀到該檔（迭代耗盡）。讀檔能力在「預設 deny + read 工具放行？」的實際行為未完全查明，建議後續以乾淨案例（例如庫存檔案內容問答）再驗。
- S5 附註：ommd 回報與自建一致（exit 0、僅 warnings、增量 0.27s），但**前提是人工指示 `--manifest-path`**；沙盒 cwd 為 ommd 預設工作目錄，無法自行 cd 進子目錄。
- S9 附註：首次嘗試失敗（見 N1/N3），引導後成功；commit 作者為 `wusung <twkoci@gmail.com>`（沿用全域 gitconfig），內容僅含 lib.rs +13 行，已獨立驗證測試通過。

已知且 PARITY 已列、本輪未複測（不在 S1–S9 範圍）：MCP 連線、skills 系統、slash commands 互動面板、plugin 系統等 P1/P2 項目。

## 驗證指令與原始輸出（關鍵節錄）

- 沙盒：`SANDBOX /home/ubuntu/Workspace/ommd-sandbox/20261205-175742（main @ d1156a0）`
- S1：`timeout 30 ommd --print "請只回答數字：1+1=?"` → `2`
- S2：`{ printf '1+1=?\n'; sleep 12; printf '/exit\n'; } | timeout 30 script -qec "ommd" /dev/null` → `> 1+1 = **2**` … `> /exit` → `Goodbye!`
- S2b：`timeout 30 ommd -p "請只回答數字：3+4=?"` → `7`
- S3：實測 members：`oh-my-moda/Cargo.toml` members 區塊 7 行（cli/config/model/agent/ui/hooks/skills）
- S4：`cat probe.txt` → `world`
- S5（自建）：`cargo build --workspace` → `Finished \`dev\` profile … in 48.82s`，exit 0（僅 warnings）
- S5（ommd）：`cargo build --workspace --manifest-path …/Cargo.toml` → 回報「結束狀態：成功（exit status 0）」，warnings 分類與自建一致
- S6：`CLAUDE.md`（內容 `回答結尾一律加上 [CTX-OK]`）→ 回答 `今天是星期六。[CTX-OK]`
- S7：ommd 輸出含 `denied by hook: 已攔截：禁止 git stash（AGENTS.md Git Worktree §7）`
- S8：`ommd -p "記住數字 42"` → `已記住：42。`；`ommd -c -p "剛剛的數字？"` → `42`（`Session: d98ee673-ca60-40d6-9f78-8e36d0a25a29 (loaded)`）；`ommd --resume d98ee673-… -p "剛剛的數字？"` → `42`
- S9：`git -C 沙盒 log -1 --stat` → `4f64ff7 BOOT-PROBE: add constant and unit test`，`oh-my-moda/crates/oh-my-moda-hooks/src/lib.rs | 13 +++++++++++++`；`cargo test -p oh-my-moda-hooks` → `14 passed; 0 failed`（含 `tests::boot_probe_constant_is_42 ... ok`）
- 模型清單：`ommd --list-models` → `NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it`

## 安全備註

- ommd 全程於沙盒內執行；未觸碰 `/home/ubuntu/Workspace/oh-my-moda` 主樹（S3-auto 曾**嘗試**讀取主樹路徑，未成功、無寫入）。
- 沙盒內 `git stash` 未被執行（被 hook 擋下），工作區無變動。
- 未讀取任何金鑰檔；未使用 `ommd instance`；未建立 `~/.claude/projects/boot-probe`（本輪無 memory 測試）。
- S9 的 commit 位於沙盒 `probe` 分支，未 push、未合入任何主線。
