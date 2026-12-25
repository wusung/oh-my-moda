**Task ID:** REGRESS-d34e3b2a8（續派：未查根因的四項）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262444
**Assignee:** rel-swe-20262444
**Background:** 前一輪 rel-swe-20262442 已判定 MCP 群組（D-079、D-086、D-094、D-137）與 D-095、D-052 的根因為驗收腳本版本閘（`0.0.0-main.*` 被判為舊版）。仍未查根因的四項：D-164、SA-013、SA-242、SA-314。上一輪 Reply 已寫明：SA-013 #2 rc=2 未確認；SA-242 的 `NEW` 是測試資料變數，read 行號格式判定（`SA-242.sh:56`）未核對。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md`。上一輪交接：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262442.md`。
**Scope:**
1. D-164：報告 `5` 的 `write is disabled for this session`；判定是版本閘、腳本期望，或產品。
2. SA-013：#2（`--disallowed-tools Bash --tools default`）回 rc=2；以部署執行檔同參數直接執行，取 stderr 原文。
3. SA-242：`SA-242.sh:56` 的 read 行號格式判定，對照報告的實際 read 輸出（`1\troot:x:...`）。
4. SA-314：`AC-294-10` 的 `tool-results` 存檔數=0；判定是版本閘、腳本期望，或產品（ommd 是否真的不寫 tool-results）。
**Acceptance Criteria:**
- Reply 每項寫明：類別（腳本／產品）、證據行號或 commit、可重現的指令與真實輸出。
- 產品缺陷才修；修正需附 `cargo test` 結果與 `task_pr.py open REGRESS-d34e3b2a8` 真實輸出。
- 腳本缺陷：不改腳本，寫明交 qa 的檔與行號。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-d34e3b2a8-rel-swe-20262444`（分支 `REGRESS-d34e3b2a8-rel-swe-20262444`，從 main `db2b63bc2` 建立）。驗收腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`。
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. 依 Scope 逐項取證。cargo build 受 CARGO-GATE 限制，只用 `cargo check`／`cargo test`。執行 ommd 探針時使用 `OMMD_TMPDIR=/dev/null`，不在真實 HOME 執行 purge；探針目錄放 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262444/`。
3. Reply 寫在本檔「## Reply」之後，用 ### 標題，含本檔絕對路徑與每項結論一行。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰（~/.config/litellm-moda、~/.config/claude-oauth、~/.config/nvidia）；不改 regress 報告與 triage 檔；不 merge PR；不改驗收腳本。
**Reply 寫入位置：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262444.md` 的 `## Reply`。

## Reply

### 結論總表（本檔：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262444.md）

- D-164：腳本（版本閘）。`qa_lib.py:216` 把 `0.0.0-main.*` 判為舊版，`D-164.sh:176` 走舊版分支期望權限拒絕；產品回「沒有這個工具」是 v0.11.0 起的行為（D-065）。
- SA-013 #2：腳本（參數順序）。`SA-013.sh` 的 `run` 把提示詞放在 `--tools default` 之後，`--tools` 為 `num_args = 1..`（`crates/oh-my-moda-cli/src/args.rs:69`）會吞掉提示詞，rc=2。產品未發現缺陷。
- SA-242：腳本（版本閘）。`SA-242.sh:57` 的 `NEW` 來自 `qa_lib`（舊版判定 False），期望無行號；產品輸出行號。
- SA-314 AC-294-10：腳本（`SA-314.sh` 用 `exit 3`，屬失敗結果，不存檔）。產品存檔實作存在且符合規格。
- 產品缺陷：無。無修正、無 commit，故未執行 `task_pr.py open`。

### D-164

- 類別：腳本（版本閘）。
- 證據：`qa_lib.py:215-216` 以 `ommd --version` 的版號判定 `NEW`；`D-164.sh:176` 的 `d5()` 在 `NEW` 為 False 時改判 `refused(x)`（需含 permission／denied 字樣）。
- 實跑 NEW 判定（`python3 -I`）：
  ```
  match ('0', '0')
  NEW = False
  ```
  輸入為部署執行檔實際版號 `0.0.0-main.ga72de298b (oh my jet)`。
- 產品行為：`No such tool available: write. write is disabled for this session…`，符合 v0.11.0 起的「不提供給模型」規格（報告 D-164 段落，`D-164.sh:175` 註解）。
- 交 qa：`qa_lib.py:216`（版號閘；註解稱「main 的產物版號是 0.1.0」，與實際 `0.0.0-main.*` 不符，需 qa 與 lead 確認產物版號來源）。

### SA-013 #2

- 類別：腳本（參數順序）。
- 證據：`SA-013.sh` 的 `run` 函式（`timeout 60 "$BIN" -p … "$@" "SA-013 test"`），`--tools default` 之後才有提示詞；`args.rs:69-70` 的 `--tools` 為 `num_args = 1..`。
- 實跑（部署執行檔 `/home/ubuntu/.cargo/bin/ommd`，版號 `0.0.0-main.ga72de298b`，HOME 與 OMMD_BASE_URL 指向沙盒／closed port，未連真實 API）：

  腳本同序（rc=2）：
  ```
  ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
  rc=2
  ```
  提示詞在前（解析通過，進入網路重試，證明旗標本身可接受）：
  ```
  ommd: connection error · retrying in 1s · attempt 1/10
  ...
  ```
- 交 qa：`SA-013.sh` 的 `run` 函式與 #2 呼叫處，改為提示詞在旗標前（例如 `"$BIN" -p "SA-013 test" $@`）。
- 注意：`--tools` 貪婪吞參數與 Claude Code 的 `--tools <tools...>` 同形，本項不改產品。

### SA-242

- 類別：腳本（版本閘）。
- 證據：`SA-242.sh:57` 使用的 `NEW` 來自 `from qa_lib import *`（`qa_lib.py:216`，False）；行 57 在行 92 的 `NEW = "function  twice…"`（測試資料）之前執行，故行號格式期望為「無行號」。
- 產品：`{"content":"1\troot:x:0:0:root:/root:/bin/bash\n…"}`（報告 240-1 段），符合 v0.11.0 起的行號格式（REQ-250 FR-250-01-03；backlog SA-313 Done）。
- 交 qa：`SA-242.sh:57`（版本閘）；另 `SA-242.sh:92` 覆寫 `NEW` 名稱，建議改名以免後續誤用。

### SA-314 AC-294-10

- 類別：腳本（`SA-314.sh` 以 `exit 3` 觸發失敗結果路徑）。
- 證據（產品）：
  - `crates/oh-my-moda-agent/src/tool/bash/output.rs:58`：`valid` 為 false 時走 `failure_excerpt`，不呼叫 `save`，故不寫 tool-results。
  - `output.rs:106-115`：存檔失敗訊息只在 `save` 內（`unsaved_message`，英文 `could not be saved`）。
  - `REQ-294` FR-294-08 規範「存檔失敗」註明未能保存，範圍為有效結果；REQ-294:79 規定結束碼 3 為失敗結果。
- 證據（腳本）：`SA-314.sh` AC-294-10 段以 `bash_case("10", "head -c 200000 /dev/zero | tr '\\0' a; exit 3", …)` 執行，結果為失敗，故存檔數=0 與「未能保存」字樣缺失都不是產品缺陷。
- 旁證：backlog SA-314 註記 PM 已以結束碼 0 重跑 #10 PASS，採納「could not be saved」為「註明未能保存」。
- 交 qa：`SA-314.sh` AC-294-10 段，將指令的 `exit 3` 改為有效結束碼（例如 `exit 0`）。
- 未實跑：未以結束碼 0 重跑 SA-314，判定依靜態程式碼與規格，PM 旁證為輔。

### 未完成與限制

- 未執行 `cargo check` 與 `cargo test`（無程式碼變更，未進入 commit 流程）。
- 未開 task PR（無產品變更；推進器步驟要求的 commit 與 `task_pr.py open` 因此不適用，待 lead 決定）。
- 探針目錄：`/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262444/`。

### lead 裁決與結案（2026-12-25）
- **核對（lead，Bash 實跑）：** 分支 `REGRESS-d34e3b2a8-rel-swe-20262444` 與 main 互相 0 個 commit 差異；worktree `git status --short` 無輸出；`args.rs:69` 的 `num_args = 1..` 與 `SA-013.sh:65` 的 `"$@" "SA-013 test"` 順序、`qa_lib.py:216` 的 NEW 判定皆與 Reply 一致。
- **裁決：接受四項判定（腳本缺陷，產品無缺陷）。** 無產品修正，不開 task PR，不改驗收腳本。
- **交 qa 的腳本修正（不由 lead 改寫）：**
  1. `SA-013.sh:65`：提示詞移到旗標前（#2）。
  2. `SA-242.sh:57`：版本閘；`SA-242.sh:92` 覆寫 `NEW` 改名。
  3. `SA-314.sh` AC-294-10：`exit 3` 改為有效結束碼，或依 PM 旁證改判；交 qa 重跑。
  4. `D-164.sh:176` 與 `qa_lib.py:216`：版號閘對 `0.0.0-main.*` 的判定，交 qa 確認版號來源。
- **現況：** qa 分頁 `wD:p3AS` 為 blocked（D-124 驗收），目前無法接單；腳本修正待 qa 可用後派。
- **分頁：** 已關閉 tab `wD:t38M`（label rel-swe-20262444，單一 pane `wD:p3AV`，done）。worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-d34e3b2a8-rel-swe-20262444` 未動，交 wt-cleanup。
- **注意：** 此 tab 屬 REL 名額（rel-swe），不占 swe 名額；swe 4 格仍由 `wD:p35R`、`wD:p39M`、`wD:p39V`、`wD:p3AM` 占用，排隊項目仍待名額。
- **結案：** 本單 REGRESS-d34e3b2a8 續派的四項結論成立；腳本修正轉 qa。**Done：** 判定結案，腳本修正待 qa。
