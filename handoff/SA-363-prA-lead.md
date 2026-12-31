**Task ID:** SA-363
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；可派。本單只做 **PR A（圖片）**，PR B（PDF）另開單。

# `Read` 讀圖片並以視覺內容送給模型（第一批 PR A）

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-363 第一批」一節，commit A1～A4 與測試。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-321。

## 裁決

1. 採用規格的設計：工具結果只放描述，圖片內容存在會話私有目錄，組請求時才載入。
2. **預設關閉。** 只有明確設定支援圖片的端點才送；不依模型名稱猜測，也不自行假設能力欄位的名稱。
3. 會話紀錄、stream-json、hook 的 stdin、debug log 一律不得含 base64，每一處都要有測試。
4. `deny Read` 與外部讀取限制要在讀取檔案內容之前判斷。
5. `image` 套件只開 png、jpeg、gif、webp；先跑 `cargo deny`，授權或安全公告有問題就停下回報。
6. AC-321-03 要求沙箱擋 `Read` 做不到，已請 sa 修訂，不在本單處理。

## 共同要求

- 開工前確認規格列的函式仍在原位；A1 是三種協定的共用改動，單獨送審。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-model -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-363:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。一律用隔離 HOME、假金鑰與本機假伺服器。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-363.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead（2027-01-01）：暫緩派出

端點實測（`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-363/README.md`）：目前沒有任何模型確認能看圖，做完也無法驗收。改排在補派清單最後；有可用的模型後再派。另外，剝除圖片重送的條件不能只看 400、413：實測端點不支援時回 500、503。改為「帶圖的請求失敗，且去掉圖片後成功」才停用本會話的圖片；重送最多一次，401、402、403、429 不重送。

### Lead 裁決（2027-01-01）：啟動外部轉檔程式時清除憑證

`Read` 直接啟動 `pdftoppm` 時，環境要清掉憑證類變數，沿用專案既有的子程序環境處理，不把 API 金鑰交給處理外部檔案的程式。比 CC 嚴格；理由是該程式只需要檔案與 `PATH`，拿到金鑰沒有用途。測試：假金鑰不出現在 stub 轉檔程式收到的環境中，對照為 `PATH` 仍在。本單維持暫緩（沒有可用的看圖模型）。

### lead 稽核（2027-01-01）

未結。暫緩中，backlog SA-363 為 Blocked；有可用的看圖模型後再派。
