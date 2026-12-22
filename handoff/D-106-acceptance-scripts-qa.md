**Task ID:** D-106（驗收腳本準備）
**From:** lead（wD:pT）
**To:** qa
**Assignee:** qa
**期限：** 含 D-106（PR #600）的 rc 部署之前。
**Background：** D-106 讓模型請求預設重試最多 10 次（429、5xx、連線錯誤），連不上或持續錯誤時約 160～200 秒才失敗。部分驗收腳本以舊的重試行為斷言，部署後會誤判或逾時。以下由 swe 讀腳本得出，未實跑；規格為 REQ-168 B 節（FR-168-16～25）。

**Lead 裁決：**
1. `D-048.sh` 5b／5c（持續 overloaded，斷言 3 個請求）：設 `CLAUDE_CODE_MAX_RETRIES=2`。新版是 1 次加 2 次重試共 3 個請求；舊版不認這個變數，預設也是 3 個。斷言不變，新舊版都適用。
2. `D-021.sh`、`SA-110.sh`、`SA-133.sh`（1b）、`SA-180.sh`（AC-180-04）以及其他由 stub 回 429／5xx、或故意連不上的腳本：目的不是測重試的，加 `CLAUDE_CODE_MAX_RETRIES=1`。
   - 設 1 仍會重試 1 次，共 2 個請求。斷言請求數的腳本要逐一確認，不可只加變數。
   - `D-021.sh` 測 fallback 切換。有下一個模型時同一模型最多重試 2 次（FR-168-24），請確認設 1 之後的切換時機，並更正註解。
3. 腳本若會清掉 `CLAUDE_*` 環境變數，要在清除之後才設。

**Steps（每步貼真實輸出）：**
1. Read 上列規格（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ 下的 REQ-168）與 /home/ubuntu/Workspace/oh-my-moda/handoff/D-106-swe-20262205.md 的 Reply。
2. 用 rg 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/ 找出全部 stub 回 429／5xx 或連不上端點的腳本，逐一 Read 相關段落，列出是否受影響。
3. 用 Edit 改寫受影響的腳本。
4. 在沙盒以目前部署版重跑每支改過的腳本，附改寫前後結果。需要真實模型額度的情境照實註明，不要略過不提。
5. 以明確 pathspec commit（訊息以 `D-106: ` 開頭，不用 -c user.name／email），貼 `git log -1 --stat`。
6. 用 Edit 在本單 Reply 寫清單、結果，以及新版部署後要再重跑的腳本。

**Acceptance Criteria：** 受影響腳本全部列出並處理；沒有放寬斷言；在目前部署版的結果不比改寫前差。

**限制：** 不改產品程式碼、不改 backlog、不判定驗收。執行 ommd 一律在沙盒內並直接包 timeout：`timeout 60 ommd … </dev/null 2>&1 | head -200`。不印出環境變數的值；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。

## Reply

**結論：** 受影響的 5 支腳本都已改寫並 commit（`ac4b55520`，未 push），沒有放寬斷言。在部署版（05f4f5c8d）上，每支改寫前後的 PASS／FAIL 數相同。另外用 D-106 分支的 debug build 預演，改寫前會變差的項目都恢復 PASS。預演不能代替部署後的重跑。

**需要 lead 處理：**
1. `SA-180.sh` 依賴的 `/tmp/fake_cls_server.py` 已不存在，repo 裡也沒有，這支腳本目前無法直接執行。建議把假伺服器收進 repo。我重建的一份在 `/home/ubuntu/Workspace/ommd-sandbox/d106/fake_cls_server.py`，不是原檔。
2. 有些腳本的 stub 用「body 含 `permission classifier`」辨識分類器請求，新版會誤判。原因是 D-070（`c4d756534`，部署版尚未包含）讓拒絕訊息也含這個詞，訊息會隨 tool_result 進入主對話請求。這與 D-106 無關，但會隨下一個 rc 一起出現。本單只修了 SA-133；下列腳本用同樣的寫法，**尚未逐支確認是否真的受影響**：SA-254、D-066、D-052、SA-294、D-034、D-050、SA-252、SA-251、SA-209-swe-ommd-edit-failure-defect、SA-117、SA-202、SA-134、SA-013、SA-203、D-057、SA-267、D-009、SA-039、D-044、SA-100、SA-261。

### Step 2：清單

**受影響，已改寫：**

| 腳本 | 改法 |
|---|---|
| D-048 | 5b 之前 `export CLAUDE_CODE_MAX_RETRIES=2`，只作用於 5b／5c；3 個請求的斷言不變 |
| D-021 | 清除環境變數之後設 1；更正第 6 行註解。實測切換時機：primary-x 送 2 次後切換，舊版送 1 次就切換 |
| SA-133 | 清除環境變數之後設 1；stub 改比對提示開頭句 `You are a permission classifier` |
| SA-180 | 只在 AC-180-04 那次呼叫設 1 |
| SA-110 | 設 1，**另外讓 stub 的錯誤回應帶 `x-should-retry: false`** |

**SA-110 比裁決多改一處：** 第 8 項斷言 `/goal` 層只送 1 個 POST。實測只設變數時，新版送 2 個而 FAIL；加標頭後（FR-168-19，請求層不重試）送 1 個，斷言不必改。代價是這支腳本不涵蓋「請求層重試」與「/goal 層重試」疊加的行為。

**有錯誤回應或連不上的情境，但不受影響：**
- 不是模型請求：D-064（`/v1/models` 500 與關閉的埠）、SA-065（doctor）、SA-100（usage 429）、SA-078（GitHub 下載）、SA-131（MCP 500）、SA-092（update）、SA-124、SA-101、D-043、D-053、D-036、SA-134、SA-095、REBRAND
- 屬於不重試的錯誤：D-017（400）、D-049（400／401）、SA-064（401）、SA-261（TLS 憑證）
- D-033 AC-2（read timeout）：新版會重試 1 次，耗時變長，仍在斷言的 4～30 秒內，未改

### Step 4：結果（PASS／FAIL）

| 腳本 | 部署版 改寫前 | 部署版 改寫後 | D-106 build 改寫前 | D-106 build 改寫後 |
|---|---|---|---|---|
| D-021 | 4／0 | 4／0 | 4／0（67s） | 4／0（6s） |
| D-048 | 18／0 | 18／0 | 17／2 | 18／0 |
| SA-133 | 8／0 | 8／0 | 6／2 | 8／0 |
| SA-110 | 4／1 | 4／1 | 3／2 | 5／0 |
| SA-180（重建的假伺服器） | 8／2 | 8／2 | 8／2 | 9／1 |

```
mod old D-021 rc=0 2s PASS=4 FAIL=0        mod new D-021 rc=0 6s PASS=4 FAIL=0
mod old D-048 rc=0 13s PASS=18 FAIL=0      mod new D-048 rc=0 11s PASS=18 FAIL=0
mod old SA-110 rc=1 126s PASS=4 FAIL=1     mod new SA-110 rc=0 126s PASS=5 FAIL=0
fin old SA-133 rc=0 8s PASS=8 FAIL=0       mod2 new SA-133 rc=0 38s PASS=8 FAIL=0
SA-180 mod old rc=1 108s PASS=8 FAIL=2     SA-180 mod new rc=1 64s PASS=9 FAIL=1
SA-110 只設變數、不加標頭：var1 new SA-110 rc=1 126s PASS=4 FAIL=1（=0 時 500：POST=2；429：POST=2）
```

**部署版上仍有的 FAIL，改寫前後相同：**
- SA-110 第 6 項：`--resume` 後 goal 未還原。D-106 build 上 PASS。
- SA-180 AC-180-03：兩版都 FAIL。腳本訊息寫 settings env 區塊未生效，但 fake log 是空的，連主對話請求都沒有，原因未查。
- SA-180 AC-180-06：部署版 75～76 秒，超過斷言的 70 秒。假伺服器是重建的，不能據此判定產品有問題。

**執行方式與限制：**
- SA-180 跑的是替換過埠號與暫存路徑的副本，HOME 指向沙盒，其餘內容與 repo 版相同。
- SA-133 改寫後只再改過一處註解，並在部署版重跑（上面的 `fin`）；D-106 build 的結果是改註解前跑的。
- D-106 build 取自 swe worktree 的 `target/debug/ommd`，建於 commit `a20f42a82` 前約 2 分鐘，未證實與該 commit 完全一致。它也包含部署版之後的 main，所以兩版差異不全來自 D-106。
- 不受影響清單中，在 D-106 build 實跑過的：D-064 15／0、SA-261 9／0、D-017 5／0、D-049 4／0、SA-065 3／1（FAIL 是 build commit 與部署戳記不符）、SA-100 4／1（第 1 項花費比對；部署版是 2／3）。其餘依讀碼判定，沒有實跑。
- D-033 只跑 AC-2 片段，兩版都 PASS（新版 print 16 秒、critique 10 秒）。AC-1／AC-3 需要真實模型額度，**沒有跑**。

### Step 5：commit

```
commit ac4b55520e49ac7bb2a421e2e0a01347e4e36cff
    D-106: 驗收腳本配合模型請求預設重試
 oh-my-moda/tests/acceptance/D-021.sh  | 7 +++++--
 oh-my-moda/tests/acceptance/D-048.sh  | 2 ++
 oh-my-moda/tests/acceptance/SA-110.sh | 5 +++++
 oh-my-moda/tests/acceptance/SA-133.sh | 6 ++++--
 oh-my-moda/tests/acceptance/SA-180.sh | 3 ++-
 5 files changed, 18 insertions(+), 5 deletions(-)
```

### 新版部署後要重跑
- 必跑：D-048、D-021、SA-110、SA-133、D-033（AC-1／AC-3 需真實模型額度）。
- 補回假伺服器後跑：SA-180。
- 經 `moda_env` 打真實端點的腳本（例如 SA-107、SA-103）：端點回 429／5xx 時，新版會持續重試到腳本的 timeout。看到 rc=124 時，先查 stderr 有沒有 `retrying in`，再判斷是不是產品問題。

記錄：`/home/ubuntu/Workspace/ommd-sandbox/d106/logs/`（`base-*` 改寫前；`mod-*`、`mod2-*`、`fin-*` 改寫後；`s180-*` 為 SA-180）。

**裁決完成：**（lead，2026-12-22）收下。SA-110 的 stub 加 `x-should-retry: false` 同意：該項驗的是 `/goal` 層，不是請求層重試。假伺服器收進 repo 與 21 支 stub 的確認，交 qa 依 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-D-070-acceptance-stubs-qa.md 處理。
