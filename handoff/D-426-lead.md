# D-426：沙箱執行期間，worktree 狀態與行內設定目錄被建成 JSON 檔（Medium）

- **Task ID**：D-426
- **執行者**：待派（在 SA-139 第一張、D-422 之後，SA-199 第一張之前；兩單改同一段，依序做）
- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/RECHECK-queue-20270101-triage.md` 的「追加複核」一節（觸發條件、改法、測試）。

## 裁決

1. 缺陷只由讀碼確認。**先寫測試取得修正前的失敗結果**；重現不了就停下回報，不改產品。
2. 只改 `~/.local/state/ommd/worktrees` 與 `~/.local/state/ommd/settings` 的佔位種類，改為 `Mark::Dir`。保護範圍不可縮小：沙箱內仍不能在這兩個目錄建立或修改檔案，要有測試。
3. 檢查保護清單中其他由程式加入的路徑，若還有目錄被當成 JSON 檔，列在 Reply，不自行擴大修改。
4. 遺留的舊佔位檔（行程被強制結束時留下）只在內容確認是佔位檔時清除；同路徑若是使用者自己的檔案，不可刪除。加一項對照測試。

## 步驟與限制

同 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md`，並加上：

- 沙箱測試一律用隔離 HOME 與暫存目錄，先斷言目標在暫存目錄內；不對真實家目錄做實驗，不改 sysctl、AppArmor。
- 需要 `bwrap` 的測試在 GitHub Actions 執行。
- check 用 `-p oh-my-moda-agent -p oh-my-moda-cli --tests`。

完成後寫 Reply 並通知 lead（`wD:pT`）。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792`（分支 `D-426-swe-20262792`，從 main 分出）。測試結果未出時不必等，先寫下一步；修正前的失敗結果放在固定 commit 的暫時 worktree 跑。送審時註明哪些測試還沒有結果。
