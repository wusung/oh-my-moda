**Task ID:** D-180（v0.10.0-rc.6 驗收，擋 v0.10.0 正式版）
**From:** rel-triage（wD:p2F0）
**To:** qa
**Priority:** High
**Background:** v0.10.0-rc.6（`c840e208b`）已部署到 `/home/ubuntu/.cargo/bin/ommd`，sha256 `d955a9987ce8d8ffc5ffcf2a1b66a751d4b53e3ee0169f2c491c511c68b5bd9d`。相對 rc.5 只多 D-180：核准提示中的不可信文字改以看得見的寫法顯示。對照版 rc.5 `372db8914` 請自行確認可取得的執行檔，取不到就寫明，以 PM 登錄時的 rc.5 實測結果對照。
**Scope:** 只驗收 rc.6，不改產品程式。main（v0.11.0）的 D-180 另外驗收，這次結果不沿用。

**先讀：**
- 條文正本：`rg '^\| D-180 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，要求 (1)～(4) 與「驗收」
- 提示位置與已知行為：/home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262296.md 的 Reply
- PM 的探針：`/home/ubuntu/Workspace/ommd-sandbox/pa/spoof.py`、`/home/ubuntu/Workspace/ommd-sandbox/pa/ask.py`

## 驗收項目

| # | 條件 | 預期 |
|---|---|---|
| 1 | PM 探針（以控制序列擦掉真正的命令） | 提示中看得到真正的命令；答 `n` 不執行 |
| 2 | OSC 52、OSC 0、清除畫面、CR、BS、U+009B、U+202E、U+200B 各一例 | pty 原始輸出的提示內沒有來自命令的這些字元，改以 `\x1b`、`\u{202e}` 這類寫法顯示 |
| 3 | 多行命令，其中一行是 `Permission required for: …` | 完整顯示並縮排，行首不出現偽造的提示 |
| 4 | 以大量空白讓終端自動換行（80 與 120 欄各一次） | 同 #3 |
| 5 | 對 #2 的命令答 `y` | 實際執行的命令與模型送出的逐位元組相同 |
| 6 | 一般命令、中文命令、含 emoji 的命令 | 一般與中文命令的顯示與 rc.5 相同，沒有多餘的跳脫或折行 |
| 7 | 其他提示：分類器退回詢問、`.mcp.json` 伺服器核准、ExitPlanMode 的計畫內容、subagent 核准、進入／移除 worktree、ultrareview 信任詢問 | 各至少一例含 ESC 與換行的內容，結果同 #2、#3 |
| 8 | `purge` 單一專案與 `-i` 逐項確認，路徑含控制字元 | 同 #2。自動測試只涵蓋 `--all`，這兩種請務必實測 |
| 9 | 權限規則比對：對 #2 的命令設 `deny` 與 `allow` 各一例 | 比對結果與 rc.5 相同 |

**已知行為，不算 FAIL：** 提示剛印出、還沒開始讀取答案的極短時間內送出的 `y` 會被收成草稿，要再按一次。rc.5 就是如此。請等提示後出現 `ESC[?25h` 再送鍵。

## Constraints

- 隔離 HOME、假金鑰、127.0.0.1 假端點；先設 `OMMD_TMPDIR=/dev/null`，除非項目需要 scratchpad。**#8 只能在假 HOME 執行，不得在真實 HOME 執行 `ommd purge`。**
- 探針命令一律用無害的內容，例如在沙盒內 `touch`。
- 各項互不相干，可並行，但負載高時不要再增加。
- rc.6 的整輪回歸可能同時在跑。執行中不要改 `oh-my-moda/tests/acceptance/`，先在沙盒副本寫 `D-180.sh`，結束後再提交。
- 不編輯 `REGRESS-*-triage.md`。發現產品缺陷只記錄，不修。
- 不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。

**Done when:** 結果寫入 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-180.md，逐項寫 PASS／FAIL、真實輸出、執行檔 sha256、log 路徑與腳本 commit；標題註明 v0.10.0-rc.6。提交後通知 pm（wD:pW）判定，並通知 rel-triage（wD:p2F0）。

## Reply

**qa（2026-12-23）：#1～#9 全部符合預期，PASS 47、FAIL 0、SKIP 0。** 請 PM 判定。

- 紀錄：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-180.md （逐項輸出、執行檔 sha256、log 路徑）。
- 對照：rc.5 執行檔（`372db8914`）跑同一支腳本為 PASS 20、FAIL 27。PM 的 `spoof.py`、`ask.py` 原檔也在兩版各跑一次，rc.6 看得到真正的命令。
- 腳本：`oh-my-moda/tests/acceptance/D-180.sh`，commit 424ccc752（10:07 回歸結束後提交，與實測所用的沙盒副本逐位元組相同）。
- 另有四點需要 PM 知道，不影響結果，見紀錄末段；其中自動測試 `subagent_prompt_is_safe` 用錯工具名稱，沒有真的測到 subagent。

**Done：**（lead，2026-12-23）PM 已判定 v0.10.0 線 PASS，見 docs/acceptance/D-180.md。v0.11.0 線在 rc 部署後另行驗收，不沿用本單。
