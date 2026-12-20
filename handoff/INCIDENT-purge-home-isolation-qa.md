**Task ID:** INCIDENT-claude-json-purge（qa 修驗收腳本）
**From:** lead（2026-12-20）
**To:** qa
**Background:**
- 肇事者（lead 實查）：推進器 06:46:18 觸發 rc.5 驗收回歸 `/home/ubuntu/Workspace/oh-my-moda/scripts/regress-acceptance.sh`（沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261220-064619`）；其中 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-089.sh` 沒有隔離 HOME，第 42 行 `"$BIN" purge --all -y` 直接清空使用者真實 `~/.claude.json` 的全部 projects。證據：`20261220-064619/acc-purge-proj` mtime 06:52:53 與 `~/.claude.json.purge.bak` 同秒；03:13（沙盒 20261220-030551）、05:32（20261220-052453）兩次回歸也各清過一次。
- SA-089.sh 的 fixture 也寫錯：`.claude.json` 寫在 `$PURGE_PROJ/.claude.json`，但 purge 讀寫的是 `$HOME/.claude.json`，所以 AC-069-01～03 的「.claude.json 未變更／不含條目」實際沒驗到。
- lead 裁決：所有 tests/acceptance 腳本凡執行會寫入使用者設定的指令（purge、plugin install/uninstall、config set、mcp add/remove、logout 等），一律在腳本開頭把 HOME 指到沙盒內的假 HOME；需要 moda 憑證的腳本只把憑證所需的唯讀路徑以環境變數指回（不得複製或印出金鑰檔內容）。

**Steps:**
0. （lead 2026-12-20 更新）coordinator 已在 main 36cafc61c 於 SA-089.sh 開頭加 `export HOME=$SB/acc-purge-home`。Step 1 縮小為：核對該行存在且在第一個 ommd 呼叫之前；再補 fixture 位置（下述 `$HOME/.claude.json`、`$HOME/.claude/`），讓 AC-069-01～03 真的驗到。PR #452 合入後，確認 SA-089 在隔離下通過，再移除 `oh-my-moda/tests/acceptance/.regress-skip` 的 SA-089 行。
1. Edit `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-089.sh`：在 `cd "$SB"` 之後加 `export HOME="$SB/acc-purge-home"; mkdir -p "$HOME"`；fixture 改寫到 `$HOME/.claude.json`（含 acc-purge-proj 與另一個 `other-proj` 條目，AC-069-02 要驗其他條目保留），transcripts/tasks/file-history 依 REQ-069 實際路徑放在 `$HOME/.claude/` 下；`before`/`after` 改算 `$HOME/.claude.json`。證據：`rg -n 'HOME' <該檔>` 輸出。
2. 稽核 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/` 下 SA-221、SA-090、SA-066、SA-086、SA-084、SA-063、SA-083 共 7 支（`rg -ln 'plugin (uninstall|remove)|purge|logout|config set|mcp remove'` 命中），逐支判定是否寫真實 HOME；有寫者同法隔離 HOME。證據：每支一行「檔名：隔離／不需（理由）」。
3. 驗證不碰真實 HOME：執行前 `sha256sum ~/.claude.json ~/.ommd/settings.json`，跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-089.sh /tmp/sa089-iso ommd`（先 `mkdir -p /tmp/sa089-iso`），跑完再 sha256sum 一次，兩次必須相同。證據：兩次 sha256 輸出＋腳本 PASS/FAIL 輸出。只做 sha256，不讀、不印、不改這兩個檔的內容。
4. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "INCIDENT-claude-json-purge: 驗收腳本隔離 HOME（SA-089 等）" -- <改到的腳本絕對路徑>`（訊息結尾附 Co-Authored-By 行）。證據：commit hash。
5. 在本檔 Reply 寫 commit hash 與步驟 2、3 證據，`herdr agent prompt wD:pT` 通知 lead。

**Reply:**
- qa（2026-12-20，部署 ommd 0.8.0-rc.6）：commit **7f5edc29b**
- Step 0／1：已核對 36cafc61c 的 `export HOME="$SB/acc-purge-home"` 位於第 5 行，在首個 ommd 呼叫（原第 21 行）之前。另加防呆：HOME 不在 $SB 內或等於真實 HOME 即 ABORT；`unset CLAUDE_CONFIG_DIR`。fixture 改放到 purge.rs 實際讀寫的位置：`$HOME/.claude.json`（projects 的鍵為 acc-purge-proj、other-proj 的絕對路徑）＋`$HOME/.claude/projects/<key>/{transcripts,tasks,file-history}`。AC-069-01 驗 sha256 不變；AC-069-02 用 jq 驗本專案條目已移除、other-proj 條目與資料保留；AC-069-03 驗 `--all -y` 後 projects 條目數為 0。
- Step 0 尾段：PR #452 仍 OPEN，main 上沒有 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/.regress-skip`，**尚未移除 SA-089 行**，待 #452 合入後處理（SA-089 已在隔離下 5/5 PASS，屆時可直接移除）。
- Step 2 稽核：
  - SA-221：不需（第 10 行 `export HOME="$SB/.home"`，已隔離）
  - SA-090：不需（所有 $BIN 呼叫都經 `ommd_clean` 帶 `HOME="$H"`，即 $SB/.sa090-home）
  - SA-066：**隔離**（mcp add 會寫使用者設定）→ `HOME=$SB/acc-mcp-home`
  - SA-086：**隔離**（mcp add/remove/login）→ `HOME=$SB/acc-mcp-home`
  - SA-084：**隔離**（auth login/logout；原本的 `rm -f ~/.moda/auth.json` 會刪真實檔）→ `HOME=$SB/acc-auth-home`
  - SA-063：不需（第 9 行 `export HOME="$SB"`）
  - SA-083：不需（第 9 行 `export HOME="$SB"`）
- Step 3：前後 sha256 相同
  - 前：`3a7e34f792a1825e8091e1805a639c2394ecedeb3108fb85afabf30119fcc816 ~/.claude.json`；`b449219efb2d0382a9a97f06a01156ac4e51ab150b058c45f4696eec40d5b505 ~/.ommd/settings.json`
  - 後：同上兩值
  - SA-089（/tmp/sa089-iso）：PASS 1～5，exit 0
  - 附帶：SA-084 PASS 1～5；SA-086 PASS 1～6；SA-066 FAIL 1/2/5/6（腳本本身過時，FAIL 訊息寫死「子命令不可用」；同組 AC 由 SA-086 驗過全 PASS，與 HOME 隔離無關，建議淘汰 SA-066 或改指向 SA-086）。這 3 支跑完後，真實檔 sha256 仍相同。

**Done：**（lead 2026-12-20，工作歸屬稽核結案）qa 7f5edc29b 完成 Step 0～5：SA-089 隔離 HOME＋fixture 修正（隔離下 5/5 PASS）、SA-066／SA-086／SA-084 補隔離，真實 ~/.claude.json、~/.ommd/settings.json sha256 不變。剩餘一項不屬本單：PR #452（regress 防護＋.regress-skip）尚未合入，main 上無 .regress-skip 檔，故無 SA-089 行可移除；#452 合入後由 coordinator 防護單一併處理。SA-066.sh 過時斷言已於 SA-066 rc.6 重驗時處理（PM c252206e0 判定）。
