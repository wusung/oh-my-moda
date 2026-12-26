**Task ID:** D-220
**PR:** #844 https://github.com/wusung/oh-my-moda/pull/844
**分支：** D-220-swe-20262457
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-220-swe-20262457
**Head：** b864fec74dbf3b462e126597fd494f4b34eb464b
**標題：** [D-220] [D-220] [D-220] D-220: 權限規則第二階段，含 find -exec 位置參數判定
**開立：** task_pr.py 2026-12-26 12:54:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-220

Bash 權限規則第二階段（REQ-153 FR-153-33～38、AC-153-20～27），含 D-194 驗收 a06 的修正。

## 改動

- **`deny`、`ask` 比對實際執行的命令：** `bash -c`、`bash <<<`、`eval`、`trap`、`find -exec` 等四種動作、`hash -p` 改名、`source <(…)`；開頭或前綴展開後可能為空（`$x touch f`、`touch$x f`、`{touch,f}`）；名稱由同一命令中的固定文字指定（`x=touch; $x f`）。內容看不出來時詢問，`-p` 拒絕。
- **`allow` 收緊：** `Bash(find *)` 不放行 `-delete`、`-exec`、`-fprint` 等；`tee` 的目標比照 `>`；`<` 讀工作目錄外的檔案要有 `Read` 規則；`eval`、`exec`、`flock`、`ionice`、`setsid`、`trap`、`watch` 不由含 `*` 的規則放行。
- **`acceptEdits` 逐段判定：** `touch a && touch b` 直接執行；有一段不是工作目錄內的檔案命令就照規則判定。先執行 `mv`、`ln`、帶選項的 `cp` 時（含由規則放行的），後面的檔案命令、`<` 讀取與寫檔要有 `Read`、`Edit` 規則；迴圈、管線、背景執行時，寫在前面的也一樣（review 退回的兩項，另補規則放行、管線與背景三種）。
- **關鍵路徑（a06）：** `find`、`xargs` 帶進腳本的路徑視為未知，`find . -exec sh -c 'rm -rf "$1"/*' _ {} \;` 判為刪除關鍵路徑。上述可能為空與變數指定的寫法也套用到刪除判定。
- **另兩項：** `$'\U0000007e'` 讀 8 位十六進位；`env "D=/" sh -c …` 的引號內設定視為已知。

**第 2 次退回的修正：** `find -exec` 的 `{}` 改依出現次數計算長度，單一字詞含 8,000 個 `{}` 時由數 GB 降為 5 MB；另補字中大括號 `t{ouc,}h f` 的比對。

**第 3 次退回的修正：** `find ~ \( -name x -o -type d \) -exec sh -c 'rm -rf "$1"' _ {} \;` 未判為關鍵路徑。改為完整判讀 `find` 的條件：任何一層括號內的 `-o`、`,`、`!` 都視為沒有排除起點；`-name` 與起點的名稱比對（備註所列的 `find ~ -name <家目錄名稱>` 也一併修正）；條件的引數（`-path -type`）不再當成條件；`-mindepth` 以最後一個為準。`indirect.rs` 新增約 30 種條件，`~`、`~/`、`/` 各跑一次。

## 測試

- `d220_real_bash.rs`：隨機產生命令，由真正的 bash 5.3.9 執行替身 `touch`；只要執行了，規則就必須擋下。CI 每組種子 400 個，本機另以每組 3,000 個（共 9,000 個）跑過，沒有漏擋。
- `d220_find_removal.rs`：a06 等 7 種刪除寫法在隔離環境執行，斷言替身 `rm` 沒有被呼叫，訊息含 `critical path`；另有對照案例確認替身接得到。
- `d220_bash_rules.rs`：AC-153-20～23、25～27 端對端。
- `d194_expansion_limits.rs`：記憶體與時間上限不變，全部通過。

**改了既有測試的預期：** `protected/tests/inline.rs`、`inline_shells.rs` 有 3 筆 `find`、`xargs` 搭配 `rm -rf "$1"/*`，原本預期「不是關鍵路徑」，正是 a06 失敗的寫法；改在 `indirect.rs` 預期為關鍵路徑。

`d140_accept_edits_exec.rs` 的 `touch 'q*' && true` 原本預期拒絕，FR-153-36 逐段判定後改為執行；另補 `touch m2 && python3 -c pass` 仍拒絕。

**完整測試：** 本版程式的 `oh-my-moda-config` 測試全部通過；`cargo test --workspace --no-fail-fast` 只有 `d149_prompt_typeahead` 的 `typed_ahead_yes_never_discards_a_worktree` 等待逾時（當時機器負載高），同一版單獨連跑 3 次皆 9 項通過。測試之後又合併 main，合併後只跑 `cargo check --tests`。

**判定時間（`--release`，20 次平均）：** 一般命令 0.11 ms、變數指定 0.05 ms、16 種組合 0.73 ms、巢狀 0.02 ms；參考值 5 ms。

## 可能擋到不會執行的命令

`x=echo; $x touch f` 只印出文字，仍會擋下（FR-153-37 已接受的代價）。

## 不在本 PR

- auto 模式中 allow 命中時略過分類器：D-133。
- `autoAllowBashIfSandboxed`：功能尚未實作（SA-337）。
- 技能的 `allowed-tools`：功能尚未實作（SA-331），AC-153-23 只驗證 `--allowedTools`、`--disallowedTools`。

## 已知限制（寫在 `docs/usage.md`）

管線或 here-doc 交給 shell 的內容；由 `read`、`printf -v`、`set --`、`for`、陣列、`${x:-…}` 取得的名稱；`flock`、`watch`、`ionice` 後面的命令不比對 `deny`；`nice -n '' 1 touch f`（只有 uutils 的 `nice` 接受）。

## 與 D-225、D-256 的關係

不依賴 D-225，也不改 `sh` 的執行方式。a06 由執行前的靜態判定擋下，不依賴 D-256 的 `rm` 攔截。

**已合入：** PR #844 12b7f96392f90156a151ff65287fbfeaca0f7ef9（pr_merge.py）
