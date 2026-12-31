**Task ID:** D-425
**From:** lead（rel-triage 代擬，2027-01-01）　**To:** swe（待 lead 指派）
**優先度：** Medium
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-425-<swe>`，分支 `D-425-<swe>`，從**含 D-423、D-424** 的 main 開出（以下簡稱 `<wt>`）

# 折疊的貼上內容送給模型時要加標記（照 CC）

## 前置（未滿足不得開工）

**D-423、D-424 合入 main。** 2027-01-01 核對 main `984bcb4c5`：兩項仍是 In Progress，`D-423-swe-20262796` 相對 main 沒有 commit。三單改同一段貼上程式。

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-425 規格：貼上內容加標記」整節，**實作前全文讀完**：格式、整理順序、跳脫、改點、系統提示、各處收到的內容、測試。
- Lead 裁決：同檔「Lead（2027-01-01）：D-425 兩點採用」。
- 需求：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-201-paste-collapse.md` 末節、AC-201-11。

## 不可做錯的五點

1. 順序：只 `trim` 使用者原始輸入 → 展開 → **先 `strip_zero_width` 再跳脫** → 包標籤；之後不得再 `trim`。
2. 相鄰的手打文字與未折疊貼上**先串接再跳脫**。
3. 回合中與排隊路徑在建立 `Item` 時就產生標記版；`queued::take` 不得重複標記。
4. 以折疊貼上開頭、內容為 `/…` 或 `!…` 的訊息當一般訊息，不執行命令。手打 `/命令` 接貼上參數維持現行。
5. `-p`（參數、stdin）完全不動。

## main 核對（`984bcb4c5`；路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-cli/src/`）

| 位置 | 現況 |
|---|---|
| `interactive/queued.rs:50`、`:58`、`:110` | `resolve`、`submit`、`take` |
| `input_queue.rs` `Item::new`（約 61 行） | `strip_zero_width(..).trim()` 在建立時展開 |
| `input_queue.rs:175` | `Check::start(&item.text)` |
| `input_queue.rs:295-319` | `mid_turn_inbox` 直接送 `item.text` |
| `paste.rs:179`、`:244` | `is_oversized`、`strip_zero_width` |
| `oh-my-moda-agent/src/agent.rs` | 800 行，**不得增行**；系統提示段落放新檔 |

D-423 合入後行號會變，以當時的 main 為準。

## 兩個 commit

1. `paste/mark.rs`、三條送出路徑、系統提示段落。
2. 顯示端去標籤、`docs/usage.md`（標「v0.12.0 起，尚未出版」）。

會話存檔存標記版、恢復畫面去標籤兩項 **CC 未測**（sa 補測中，結果不同再改）；舊會話沒有標籤，恢復時要正常顯示，須有測試。

## 步驟

1. 先寫 `cli/tests/it/d425_paste_marks.rs`（依字母序登記到 `main.rs`），確認修正前失敗。
2. 先跑一遍 `sa201_paste_collapse` 與比對 transcript 整串的測試（`sa201_ac08_*`），把會失效者列在 Reply。需要改斷言時停下回報。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-425:` 開頭，只加明確檔案。
4. 做法記在 `<wt>/docs/notes/swe/D-425.md`；hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## 限制

本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d425_`（項數要大於 0），一律用隔離 HOME、127.0.0.1 stub 與假金鑰；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply

### Lead 補充（2027-01-01）：規格已定案，等 D-423、D-424 合入後派工

- sa 補測完成（`78b393c46`，REQ-201 末節）：存檔存標記版、恢復與清單標題去標籤，都與本單一致，上文「CC 未測」不再適用。
- 折疊貼上以 `!` 開頭時**不執行**，pm 已核准這項與 CC 不同之處。手打 `!` 之後再貼上，照常執行。兩者各要有一項測試。

### Lead 派工（2027-01-01）

**執行者：swe-20262796**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-425-swe-20262796`（分支 `D-425-swe-20262796`）。

- 前置改為：分支已從 D-423 分支 `ed019b321`（含 D-424）分出，不必等它合入。D-423 合入 main 後再併入 main；它若有修改，先併入再送審。
- 第 1 個 commit 送審後不必停下，接著寫第 2 個。測試結果未出時不必等；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。
