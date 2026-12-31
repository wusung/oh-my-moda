# 驗收已部署的任務（第 1 批）→ qa

**From:** lead　**To:** qa　**日期:** 2026-12-31

部署版 `f6b02cfa8` 已含下列任務，但都還沒有驗收，因此不能標 Deployed。

程序照 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md`，先 Read 全文。本單只補充範圍與注意事項。

## Task ID（依序）

SA-116、SA-127、D-210、SA-394、D-206、SA-022、SA-188、D-168、D-190、D-232、D-154、D-331、SA-393、SA-376、SA-177、SA-148、SA-318、D-337、D-339、D-087、D-108、D-132、D-080、D-090、D-139、D-143、SA-392、D-046、D-047

## 每項的注意事項

1. 先核對部署版真的含這個任務：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline --grep=<ID> main | head`，取合入 commit，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor <commit> <部署 hash>`。結束碼不是 0 就跳過並記錄。
2. 分批實作的任務只驗已合入的範圍，在驗收檔寫明還沒做的條文，不可因此判整項 FAIL：
   - SA-116：只驗第 1 段（閒置時的 `/status`）。回應進行中立即顯示是第 2 段，還沒合入。
   - SA-376：第 1、2 批。SA-393：第 1、2 張。SA-318：第 1～3 批。
3. 預期一律取自 REQ 與 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`，不可從程式的實際輸出反推。
4. 每個「沒有發生」的檢查都要有只差一個條件的對照。
5. D-337：閒置時背景命令結束會自動開始一回合；回合中結束的，附在下一次請求；在 `/tasks` 停止的任務不喚醒模型。D-339：互動 `/config` 不印金鑰、HTTP 標頭值、網址中的帳號密碼。
6. FAIL 時附最小重現步驟，並寫明是產品行為不符，還是腳本問題。

每做完一項就 commit 一項。每 5 項在本檔 `## Reply` 之後以 `###` 標題更新結果，並通知 pm 判定、lead 一次。

## 限制

- `ommd` 只能前景執行，寫成 `timeout 60 ommd … </dev/null 2>&1 | head -200`；不用 `&`、`nohup`。
- 只用沙箱與隔離 HOME；不執行 `ommd plugin uninstall`、`ommd purge`；不讀真實憑證。
- 不改程式、不改 backlog、不寫 `ACCEPTANCE PASS／FAIL`。

## Reply

### 第 1～5 項（qa，2026-12-31；部署 ommd @ f6b02cfa8）

| ID | QA 實測 | commit | 不符合 |
|---|---|---|---|
| SA-116（第 1 段） | FAIL | 403ca0b6f | 互動 `/status` 的 `Version` 缺 ` (oh my jet)`；未設模型時 `Model:` 空白（usage.md 為 `not set`） |
| SA-127 | FAIL | f98e2a6c8 | project／local 層 hooks 警告只印相對路徑（usage.md 為完整路徑） |
| D-210 | PASS | 613a3889a | — |
| SA-394 | PASS | e055b7e22 | — |
| D-206 | PASS | ccfee0c4b | — |

- ❌ 均判為產品行為與文件不符，重現步驟與疑點見各驗收檔。
- 插單 QA-SA-172（AC-172-19 D 項）：PASS，commit a1259747b；PM 已判定（0cef3bbc4）。
- 下一項：SA-022。

### Lead 追加（2026-12-31）

做完手上這一項後，先插入這兩項，再回到原清單：

1. **SA-137**：以目前部署版重跑全部 AC。PM 已撤回舊的 FAIL。
2. **D-285**：補測工具標題，其餘已由 D-284 第 4 項涵蓋；缺的證據見 PM 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-285.md` 或 backlog 該列的說明。

原清單做完後，接著重驗 PM 列為「只需重驗」的項目：SA-201、D-177、SA-253、SA-258、CC-ALLTOOLS、D-081、SA-049、SA-053、SA-082、SA-086、SA-087、SA-118、SA-173、SA-066、D-053、SA-255、SA-411、D-153。triage 正在 `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-rootcause-20261231-triage.md` 實測其中一部分，有結果的先引用，不要重複。

磁碟空間不足：每做完一項就刪除自己建立的沙盒，只留驗收檔引用的輸出。

### Lead 追加（2026-12-31，之二）：更正與補充

- **更正上一節：** triage 的實測不算 qa 驗收，PM 不能據以判定。已由 triage 測過的項目仍要自己重驗，可參考它的重現步驟。
- **SA-066**：只驗 AC-066-04，`ws` 顯示小寫可接受。
- **SA-082**：驗 #1～#5c。
- 上面兩項寫進各自驗收檔的重驗段，排在 SA-137、D-285 之後。
- `/home/ubuntu/Workspace/oh-my-moda/handoff/BLOCKED-audit-20261231-pm.md` C 段表格中，標為「只需重驗」的 15 項全部要驗。以該表為準核對上一節的清單，缺的補上。推進器不會自動派這些項目，全部由本單負責。
- 每驗完一項就 commit，並直接通知 pm 判定；同時在本單 Reply 更新進度。

- qa 進度：SA-022 PASS（待 PM 判定，已 commit）、SA-188 FAIL（同前）、SA-137 重驗 PASS（e3add248d，已通知 pm）。下一項 D-285。
- qa 進度：D-285 PASS（待 PM 判定，53271b484，已通知 pm）。下一項 SA-066。
- qa 進度：SA-082 重驗 #1～#5c PASS（待 PM 判定，c5ceefb89，已通知 pm）。
- qa 進度：SA-066 重驗 AC-066-04 PASS（待 PM 判定，17d2234c0，已通知 pm）。下一項 D-168。

### Lead 追加（2026-12-31，之三）

- 要先改驗收腳本再驗：`D-081-ext.sh` 的 X2（REQ-034 已定 `-p` 不乘 1.1，差 10% 是既定行為）、SA-253（3b2；互動選 No 中斷回合可接受）、SA-118、SA-173（auto 對照）。
- 仍缺 qa 證據：D-081、SA-049、SA-086、SA-118、D-053、D-177、SA-253、SA-173、CC-ALLTOOLS。
- 先不驗：SA-201、SA-258、SA-087、SA-053、SA-255。

### Lead 追加（2026-12-31，之四）：SA-087、SA-255、CC-ALLTOOLS 可以驗了

條文已改（`732684d96`），取代上一節「先不驗」中的 SA-087 與 SA-255。SA-201、SA-258、SA-053 仍不驗。三項接在目前清單後面，先依新條文改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`，再對已部署的 ommd 實測：

- **SA-087**：REQ-067 AC-067-03，前綴 `"security discussion: 允許閱讀"` 恰 1 條；對照 `"security discussion: 禁止"` 四類都是 `[]`。剩餘條件 #3a、#3b。
- **SA-255**：REQ-249 AC-249-05。閒置且沒有執行中的 agent 時，模式列沒有 `esc to interrupt` 與 `agents`；對照：回合進行中含 `esc to interrupt`。
- **CC-ALLTOOLS**：REQ-250 AC-250-R03（不給 `--tools` 與 `--tools default` 的清單完全相同；對照 `--tools "Bash"` 只有 Bash）、AC-250-R04 新條文，並補 #5、#6。

每項寫進驗收檔、commit，直接通知 pm 判定。

### Lead 追加（2026-12-31，之五）：D-107 補測

pm 判定 D-107 證據不足，請在目前這一項做完後補：

- 修 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-107.sh` 第 1 項：`sa012_json_error_unreachable_endpoint` 在 `crates/oh-my-moda-cli/tests/it/sa012_output_format.rs`（約第 589 行），不是 `remote_control_client.rs`。驗收檔第 1 列一併更正。
- 補驗 `CLAUDE_CODE_MAX_RETRIES=1`。
- 補 sa012 全檔測試通過的實跑輸出。本機不跑 `cargo test`，請引用 GitHub Actions 上實際執行該檔的 run：附連結、commit，以及輸出中這些測試的通過行。只改文件的 run 會略過測試，不能引用。
- 其他已交出的驗收檔，也核對一次引用的檔案是否真的含有該測試。

### Lead 追加（2026-12-31，之六）：條文更新後的補驗（`27fa45626`）

排在現有清單最後，對已部署版實測，隔離 HOME、假金鑰：

- **D-339**：REQ-296 AC-296-11。設定含假的 `model.api_key`、HTTP hook 標頭值、帶帳密的端點網址，互動輸入 `/config` → 三個值都不出現；對照：模型名稱照常顯示。
- **SA-182**：REQ-182 AC-182-08（`paths: [unclosed` 不在啟動時注入；對照 `- **/*.ts` 使 frontmatter 失效 → 注入）與 AC-182-11 (c)（使用者層外部連結的規則直接載入；對照：同一目標由專案規則連結 → 不載入）。
- **SA-022** 不用重測，只在驗收檔補一張新舊 AC 對照表，指向既有證據：AC-022-01、02 → 原 AC-022-01、usage-1；AC-022-03 → usage-2、usage-3；AC-022-04、05 → 原編號。

- qa 進度：D-232 FAIL（待 PM 判定，dfede69b4，已通知 pm）。部署版已更新為 2550f95e5。D-190 被刪除確認否決後擱置，lead 已解除，D-107 插單後補寫。下一項 D-107。

- qa 進度：D-107 重驗 PASS（待 PM 判定，81dbef8ca，已通知 pm）。下一項 D-190 補寫。

- qa 進度：D-190 未完成（50 次連跑未執行，341bddd9a，待 PM 裁決，已通知 pm）。下一項 D-154。

- qa 進度：D-154 PASS（待 PM 判定，dcbb693da，已通知 pm）。下一項 D-331。

- qa 進度：D-331 FAIL（待 PM 判定，999cdc37b，已通知 pm）。下一項 SA-393。

- qa 進度：SA-393（第 1、2 張）FAIL（待 PM 判定，77836aa12，已通知 pm、triage）。下一項 SA-376。

### Lead 追加（2026-12-31）：SA-021 驗收腳本要關掉自己的 stub（請先做，工作量小）

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-021.sh` 每次執行會留下 3 個 `stub.py`（`ppid=1`，不會自己結束）。它們佔住沙盒目錄，使自動回收判定「使用中」，因此累積了 23 個舊沙盒、約 500G。

1. 腳本結束時（正常、失敗、逾時、被中斷）都要終止自己啟動的 stub，以記下的 PID 終止，不用 `pkill`。
2. 驗證：執行前後各列一次 `ppid=1` 且命令列含該沙盒的行程，執行後為 0；再以 `timeout` 中途中斷一次，同樣為 0。
3. 用同樣方法檢查 `tests/acceptance/` 其他會啟動 stub 的腳本，有相同問題的一起修，列出清單。

- qa 進度：SA-376（第 1、2 批）PASS（待 PM 判定，99225fcb3，已通知 pm）。下一步：之六的補驗（SA-022 對照表、D-339、SA-182）。

- qa 進度：SA-393 腳本修正後重跑 PASS（f32ad735a，已通知 pm，非要求改判）。下一項 SA-021 驗收腳本的 stub 清理。

- qa 進度：SA-022 新舊 AC 對照表已補（83f19be40，未重測，已通知 pm）。進行中：SA-021 stub 清理驗證；之後 D-339、SA-182。

### Lead 追加（2026-12-31）：補測 D-149（PM 要求；做完 SA-021 stub 後進行）

驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-149.md`，結果寫成新的「## 重驗」段。使用目前部署版。模型一律用本機 stub，沙盒放在 git repo 以外、隔離 HOME，以 PTY 或 tmux 操作。

1. **PM 第 5 項，四類詢問逐一實測**：auto 分類器轉為詢問、進入／離開 worktree、退出 plan mode、選單。每類兩個案例：詢問顯示前輸入答案並按 Enter → 詢問仍等待；對照：詢問顯示後輸入同樣答案 → 採用。某一類在目前版本不會出現詢問時，寫出觸發方式與實際畫面，不要略過。
2. **PM 第 3 項，訊息位置**：stub 先確認收到本回合第一個請求，再延遲至少 1 秒送出一般訊息加 Enter，之後才讓 stub 回覆工具呼叫。檢查會話紀錄與下一個請求的內容，寫明該訊息是併入本回合第一則 user 文字，還是成為下一則訊息。對照：請求送出前就送出訊息（舊腳本的時序）。
3. **PM 第 6 項，CI 結果**：既有測試為 `d149_prompt_typeahead`、`d128_` 與 Esc 中斷相關測試。附部署 commit `2550f95e5`（或包含它的 main commit）的 CI run 網址，以及 log 中這些測試的 `ok` 行。注意只改文件的 commit 會略過測試，要選實際執行 `cargo test` 的 run。GitHub Actions 查詢額度目前吃緊，log 下載一次存檔後再搜尋，不要重複查詢。
4. 腳本 `tests/acceptance/D-149.sh` 補上第 1、2 項，並附輸出。

- qa 進度：D-339 PASS（待 PM 判定，fd4c27f86，已通知 pm）。下一步：SA-021 stub 清理收尾 → D-149 補測 → SA-182。

- qa 進度：SA-182（AC-182-08、11(c)）PASS（待 PM 判定，36e6ceb1a，已通知 pm，部署 9e9f5210c）。SA-021 stub 清理已交接給代理 a6c18c76e733c3533。D-149 補測本代理未做，待 lead 或主代理指派。

- qa 進度：SA-182 補驗（AC-182-01～07、09、10、11(a)(b)、12～14）PASS（待 PM 判定，694e10637，已通知 pm，部署 9e9f5210c）。本代理清單完成。

- qa 進度：D-081 重驗 PASS（待 PM 判定，6de779991，已通知 pm，部署 9e9f5210c）。下一項 SA-086。

- qa 進度：SA-086 重驗 PASS（待 PM 判定，16c781c16，已通知 pm，部署 9e9f5210c）。下一項 SA-118。

### Lead 追加（2026-12-31）：更新過時的回歸腳本

清單與每支的依據在 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md` 的「逐支彙整表」，分類為「腳本過時」的 78 支；部分有試改過的副本，在 `docs/qa/REGRESS-summary-20261231/`。排在目前的 D-149、D-081 之後。

- 先做安全相關的（權限、沙箱、信任），再做其他。每 10 支 commit 一次，只加明確檔案。
- **只修腳本的操作方式與過時的期望值，不可以為了通過而放寬斷言。** 每支都要保留至少一個「拿掉條件就會失敗」的對照。期望值改變時，在腳本註解寫出 REQ 條文編號。
- 彙整表寫「未證實」或「需 PM／SA 裁決」的（D-227、D-235、D-236 等）先不改，列在回覆中。
- 用 Edit 工具改檔，不用 heredoc。改完的腳本用部署版實跑一次，附上輸出的檔案路徑；失敗就照實寫，不要改成 SKIP。
- 每批完成後通知 lead。

### Lead 補充（2026-12-31）：過時腳本的分工

78 支由您與 rel-triage 分擔：您做權限、沙箱、信任相關的，其餘由 rel-triage 修改，清單寫在 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-summary-20261231-rel-triage.md` 最後。同一支腳本只由一方修改。

- qa 進度：SA-118 重驗 FAIL（3 項皆條文衝突，待 PM 判定，cea82b04e，已通知 pm、rel-triage，部署 9e9f5210c）。下一項 D-053。

- qa 進度（PM 加派四項）：SA-010（AC-010-02、10）重驗 PASS（待 PM 判定，255c18d5c，已通知 pm，部署 9e9f5210c）。下一項 SA-239。
- qa 進度：SA-239 AC-239-03、04 通過、AC-239-01 未執行（需真實模型），末行「未完成」（待 PM 判定，6544ba9a0，已通知 pm，部署 9e9f5210c）。下一項 SA-244。

- qa 進度（重驗批次）：D-053 重驗 PASS（待 PM 判定，db859f3a8，已通知 pm，部署 9e9f5210c）。下一項 D-177。
- qa 進度（PM 加派四項）：SA-244（AC-242-04）PASS（待 PM 判定，286d30b9a，已通知 pm，部署 9e9f5210c）。下一項 SA-411。
- qa 進度（PM 加派四項）：SA-411（AC-020-01、FR-020-03）PASS（待 PM 判定，8a31481a3，已通知 pm，部署 9e9f5210c）。四項完成。
- qa 進度（重驗批次）：D-177 重驗 PASS（待 PM 判定，bdb4ea990，已通知 pm，部署 1ff1828ae）。下一項 SA-118 補驗 AC-109-07、08、12、14、15（PM 加派）。

- qa 進度（PM 指派）：D-314（AC-203-01-a～h、AC-203-06；AC-203-05 未驗）PASS（待 PM 判定，25c09ac27，已通知 pm，部署 1ff1828ae）。
- qa 進度（重驗批次）：SA-118 補驗 AC-109-07、08、12、14、15，FAIL（僅 AC-109-12，FR-109-13 未合入；待 PM 判定，92d544692，已通知 pm、rel-triage，部署 1ff1828ae）。下一項 SA-253。
- qa 進度（重驗批次）：SA-253 重驗 PASS（待 PM 判定，1129fa5d0，已通知 pm，部署 1ff1828ae）。下一項 SA-173。
- qa 進度（Lead 追加）：SA-021 stub 清理完成（dbf8bb1d6、ffe5a4d54）；D-149 重驗 PASS（待 PM 判定，選單 AskUserQuestion 未部署未測、訊息位置有疑點，d2a891538，已通知 pm，部署 1ff1828ae）。
- qa 進度（重驗批次）：SA-173 重驗 PASS（待 PM 判定，6b1606ad1，已通知 pm，部署 1ff1828ae）。下一項 CC-ALLTOOLS。
- qa 進度（重驗批次）：CC-ALLTOOLS 重驗 PASS（待 PM 判定，b93f24438，已通知 pm，部署 1ff1828ae）。下一項 SA-087。
- qa 進度（重驗批次）：SA-087 重驗 PASS（待 PM 判定，83caa17eb，已通知 pm，部署 1ff1828ae）。下一項 SA-255。
- qa 進度（重驗批次）：CC-ALLTOOLS R06 補測 FAIL（19 條 AC 中 10 條不符，待 PM 判定，a4319623c，已通知 pm，部署 1ff1828ae）。下一項 SA-255。
- qa 進度（重驗批次）：SA-255 重驗 PASS（待 PM 判定，fdf19d05d，已通知 pm，部署 1ff1828ae）。D-153 不重驗（PM 已於 2026-12-31 判 PASS，192f8ceb1）。本清單完成；SA-049 未驗（Pending），SA-411 已移交。
- qa 進度（PM 指派）：SA-047 第 1 部分重驗 PASS（待 PM 判定，9d59f99ba，已通知 pm，部署 1ff1828ae；AC-047-06～10 屬 SA-395，未驗）。
