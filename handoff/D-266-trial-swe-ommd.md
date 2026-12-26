# D-266 試用：部署版 cf294370a 上 `ommd plugin install／list／update` 的版本輸出 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26
**Task:** 持續試用。D-267 已完成（Reply 已寫）。D-266 狀態 Done（PR #781 已合入、rc.2 驗收 PASS），最近合入、沒有試跑過，純 CLI，改試用。
**性質：試用。** 只跑已部署的執行檔，不改任何程式碼、不 commit、不 push、不開 PR、不改 backlog、不通知 lead／platform。成果不進系統。
**部署版：** cf294370a（`ommd --version` 應顯示 `0.0.0-main.gcf294370a`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-266-trial-swe-ommd`（分支 `D-266-trial-swe-ommd`，基準 aa2017050，已建好）。
**沙盒：** `/home/ubuntu/Workspace/ommd-sandbox/d266-trial`。產物都放這裡，不放 /tmp，不放 worktree 內。沙盒 `home/` 是測試用 HOME（含測試用 gitconfig），不要改它，也不要讀取真實使用者的設定。
**已備妥：** `src/demo/` 是一個外掛，`plugin.json` 的 `version` 為 `1.0.0` 加上 ESC 控制字元（以 ESC 字元 27 寫入，不用反斜線寫法）。不要修改它。

## 需求（D-266 條目）
- `plugin list` 與 `plugin update` 的輸出，外掛的 `version` 不得原樣印出控制字元（可改變終端機畫面）。
- 剛安裝的外掛，版本不得空白。
- 更新時 install 命令失敗要回報，不靜默。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行，貼真實輸出；寫在回覆裡不算執行。
- 不跑 cargo、不 build、不 git stash／fetch／push、不改 worktree 內任何檔案。
- 每條 ommd 指令都要：`timeout 60 <指令> </dev/null 2>&1 | head -200`，前面設 `HOME=/home/ubuntu/Workspace/ommd-sandbox/d266-trial/home`，並在沙盒目錄內執行。
- 輸出要檢查有沒有原始 ESC：用 `cat -v` 或 `od -c` 呈現，不要直接印出含 ESC 的原文到終端機（那會弄亂畫面）。
- 每一步的 exit code 用 `; echo "exit=$?"` 接在後面貼出。
- 不要用 Read tool 開 usage.md。所有路徑用完整絕對路徑。

## 步驟 1：確認執行檔版本
Bash：`timeout 20 ommd --version </dev/null 2>&1 | head -1`
應為 `0.0.0-main.gcf294370a`。不是的話在 Reply 寫明實際版本，然後停止。

## 步驟 2：安裝植入的外掛（本機路徑）
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d266-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d266-trial/home timeout 60 ommd plugin install /home/ubuntu/Workspace/ommd-sandbox/d266-trial/src/demo </dev/null 2>&1 | head -200 | cat -v; echo "exit=$?"`
若 install 不接受本機路徑（例如要求名稱或網址），如實貼出輸出與 exit，並在 Reply 說明，然後改用 `--json` 旗標重跑一次貼出，再進步驟 3 之後的檢查，但在 Reply 註明「install 未能接受本機路徑」。

## 步驟 3：列出外掛（一般輸出與 --verbose）
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d266-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d266-trial/home timeout 60 ommd plugin list </dev/null 2>&1 | head -200 | cat -v; echo "exit=$?"`
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d266-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d266-trial/home timeout 60 ommd plugin list --verbose </dev/null 2>&1 | head -200 | cat -v; echo "exit=$?"`
檢查：輸出中是否出現 `^[` 形式的原始 ESC（代表控制字元被原樣印出，是缺陷）；版本欄是否為空白。

## 步驟 4：更新外掛
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d266-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d266-trial/home timeout 60 ommd plugin update demo </dev/null 2>&1 | head -200 | cat -v; echo "exit=$?"`
檢查：同步驟 3；另外若更新失敗，失敗訊息是否清楚回報（不是靜默 exit 0）。

## 步驟 5：統計 ESC 出現次數
Bash：`cd /home/ubuntu/Workspace/ommd-sandbox/d266-trial && HOME=/home/ubuntu/Workspace/ommd-sandbox/d266-trial/home timeout 60 ommd plugin list --verbose </dev/null 2>&1 | head -200 > out-list.txt; timeout 60 ommd plugin update demo </dev/null 2>&1 | head -200 > out-update.txt; python3 -I -c "
import sys
for f in ['out-list.txt','out-update.txt']:
    d=open(f,'rb').read(); print(f, 'raw_ESC_count=', d.count(bytes([27])), 'bytes=', len(d))"`
預期：兩個檔的 raw_ESC_count 都是 0（D-266 的修正）。貼出這段 python 的原始輸出。

## 步驟 6：確認沙盒與 worktree 狀態
Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-266-trial-swe-ommd status --short`
必須沒有輸出。

## 步驟 7：寫入 Reply
用 Edit tool 把本檔最後一行 `REPLY-PENDING` 換成下列內容（照實填）：
- 步驟 1 版本原始輸出
- 步驟 2：install 的輸出與 exit；是否接受本機路徑
- 步驟 3、4：list 與 update 的 cat -v 輸出原文，以及是否看到 `^[`、版本欄是否空白
- 步驟 5：兩個 raw_ESC_count
- 步驟 6：worktree 狀態原始輸出
- 結論：D-266 的三項需求（控制字元、版本空白、更新失敗回報）各自通過／未通過
- 「未跑 cargo test、未改程式碼、成果不進系統」

## Reply

- 步驟 1 版本原始輸出：
  `0.0.0-main.gcf294370a (oh my jet)`，exit=0。符合預期，繼續。

- 步驟 2：install 輸出與 exit；是否接受本機路徑
  接受本機路徑。輸出（cat -v）：
  ```
  M-bM-^\M-^S M-eM-7M-2M-iM-)M-^WM-hM--M-^IM-fM-^\M-,M-eM-^\M-0M-eM-$M-^VM-fM-^NM-^[M-oM-<M-^Z/home/ubuntu/Workspace/ommd-sandbox/d266-trial/src/demo (1 M-eM-^@M-^KM-eM-^EM-^CM-dM-;M-6)
  M-eM-7M-2M-hM-<M-^IM-eM-^EM-% 1 M-eM-^@M-^KM-eM-^EM-^CM-dM-;M-6M-hM-^GM-3M-gM-^UM-6M-eM-^IM-^MM-eM-7M-%M-dM-=M-^\M-iM-^ZM-^NM-fM-.M-5
  M-eM-$M-^VM-fM-^NM-^[ 'demo' M-eM-7M-2M-eM-.M-^IM-hM-#M-^]M-dM-8M-&M-eM-^UM-^_M-gM-^TM-(
  ```
  exit=0。安裝成功，未靜默失敗。

- 步驟 3、4：list 與 update 的 cat -v 輸出原文，以及是否看到 `^[`、版本欄是否空白
  plugin list：
  ```
  Installed plugins:
    - demo (v1.0.0\u{1b}[2J) [enabled] source=default
  ```
  exit=0。
  plugin list --verbose：
  ```
  Installed plugins:
    - demo (v1.0.0\u{1b}[2J) [enabled] source=default
        installed_at: 1798225974
  ```
  exit=0。
  plugin update demo：
  ```
  Error: PLG_UPDATE_UNSUPPORTED M-eM-$M-^VM-fM-^NM-^[ 'demo' M-eM-0M-^ZM-fM-^\M-*M-fM-^TM-/M-fM-^OM-4M-fM-^[M-4M-fM-^VM-0M-oM-<M-^HM-eM->M-^^M-fM-^\M-,M-fM-)M-^_M-hM-7M-/M-eM->M-^Q /home/ubuntu/Workspace/ommd-sandbox/d266-trial/src/demo M-eM-.M-^IM-hM-#M-^]M-oM-<M-^IM-oM-<M-^LM-gM-^IM-^HM-fM-^\M-,M-fM-2M-^RM-fM-^\M-^IM-fM-^TM-9M-hM-.M-^J
  ```
  exit=0。
  是否看到 `^[`（原始 ESC）：未看到（cat -v 未顯示 `^[`；步驟 5 raw_ESC_count 皆為 0）。版本欄非空白（顯示 `v1.0.0...`）。

- 步驟 5：兩個 raw_ESC_count
  `out-list.txt raw_ESC_count= 0 bytes= 102`
  `out-update.txt raw_ESC_count= 0 bytes= 1088`

- 步驟 6：worktree 狀態原始輸出
  `git status --short` 無輸出，exit=0（乾淨，未改任何檔案）。

- 結論：D-266 的三項需求
  1. 控制字元不被原樣印出：通過（raw_ESC_count=0，兩檔皆無原始 ESC 位元組）。
  2. 剛安裝的外掛版本不得空白：通過（顯示 `v1.0.0...`）。
  3. 安裝/更新失敗要回報、不靜默：update 印出 `Error: PLG_UPDATE_UNSUPPORTED` 訊息，非靜默（通過）。

- 監看端更正（OMMD-WATCH，2026-12-26 03:27）：上面「結束碼為 0」不成立。步驟 4 的指令是 `… | head -200 | cat -v; echo "exit=$?"`，`$?` 取的是管線最後一段（`cat -v`）的結束碼，不是 ommd 的。監看端不經管線重跑，`ommd plugin update demo` 的真實結束碼為 1（`ommd exit=1`，原始輸出仍是 `Error: PLG_UPDATE_UNSUPPORTED …`）。第 3 項結論不變：通過。本單的 exit 寫法有缺陷，之後的試用單改用 `set -o pipefail` 或不經管線。

- 未跑 cargo test、未改程式碼、成果不進系統。
