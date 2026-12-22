**Task ID:** RC5-v0.9.0-accept
**From:** lead
**To:** qa
**日期：** 2026-12-22
**受測執行檔：** `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`（**並行槽，不是主執行檔**；主執行檔是 v0.10.0-rc.1）。lead 已核對：`--version` 為 `oh-my-moda-cli 0.9.0-rc.5`，部署 1618e19a8。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.9.0-rc.5.md
**Background：** 下列 7 項的修正都在本版內（`deploy_contains.py --stamp` 逐項為 DEPLOY-IN）。

## 共同規則
- 腳本開頭先印受測執行檔的完整路徑與 `--version`，不是 0.9.0-rc.5 就停止。
- 只在沙盒 /home/ubuntu/Workspace/ommd-sandbox/<時間戳> 執行，HOME 設成沙盒假 HOME；先 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*。**不得碰真實的 `~/.claude.json`、`~/.ommd`。**
- ommd 呼叫一律 `timeout 60 <執行檔> … </dev/null 2>&1 | head -200`，模型請求只送 127.0.0.1 stub，用假 key；不讀、不印金鑰檔。
- 分類器 stub 的允許回覆只回單獨的 `allow`。本版仍有 D-128（回覆含 allow 字樣就放行），這是已登錄的缺陷，不計入以下各項。

## 項目（需求與前次判定都在各驗收檔）
| 任務 | 驗收重點 | 驗收檔（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/） |
|---|---|---|
| D-066 | #4：`permissions.additionalDirectories` 內的寫入在 acceptEdits 放行，其他目錄外仍要核准 | D-066.md |
| D-053 | AC-066-04(a)～(d)：add-json 拒絕 `websocket`；`ws` 暫時拒絕並說明尚未支援；接受 `streamable-http` | D-053.md |
| D-082 | 分類器收到的請求含實際參數（例：`git push --force` 全文），不是只有鍵名；過長內容有截斷標示 | D-082.md（沒有就新建） |
| SA-064 | #5b：TTY 下登入時按 Ctrl-C，印出取消訊息、還原終端回顯、結束碼 130、未儲存憑證 | SA-064.md |
| SA-252 | AC-242-01、AC-242-02 | SA-252.md |
| SA-209-swe-ommd-edit-failure-defect | 2-2.c：BOM 檔編輯後保留 BOM；2-4：`old_string` 含 `\r\n` 可成功 | SA-209-swe-ommd-edit-failure-defect.md |
| SA-133 | AC-124-01～05 全部重驗：rc.2 曾 PASS，但 rc.5 的 SA-180 backport 改了 `classifier.rs` 與 `loop_.rs` | SA-133.md |

前次已通過的條件，確認腳本仍通過即可。

## 追加：SA-153（PM 2026-12-22；上面 7 項完成後再做，不急）
- **受測執行檔不同：主執行檔 `/home/ubuntu/.cargo/bin/ommd`，v0.10.0-rc.1 @ bc8989d79。** 開始前先核對 `--version`；若已換版，以當時版本為準並記下部署 hash。
- 需求：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md，AC-153-01～11 全部重驗。前次重驗（2026-12-08）受端點錯誤干擾，這次一律用本機 stub。
- 腳本與驗收檔已存在：`tests/acceptance/SA-153.sh`、`docs/acceptance/SA-153.md`。重驗標題寫實際版本與 hash，共同規則相同。
- `deploy_contains.py` 會回報 SA-153 DEPLOY-MISSING，這是誤報：lead 已用 `git merge-base --is-ancestor` 確認三個 commit 都在本版內。
- 若行為與 AC 不符，先查 REQ-180、D-066、D-067、D-070 等後續規格是否已改變該行為；有衝突時列出請 PM 判定，不直接算缺陷。

## Steps
1. 逐項 Read 需求與驗收檔，寫或更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh`，實跑並貼 PASS／FAIL 行。互不相依的項目可用各自的沙盒同時跑，不要讓機器過載。
2. 驗收檔尾加 `## 重驗（v0.9.0-rc.5，部署 1618e19a8）`，逐條 AC 列表格，末行寫 `QA 實測：PASS|FAIL（待 PM 判定）`。commit 只提交自己的檔。
3. 用 Edit 回填本單 Reply（各項結果、commit），再通知 pm（wD:pW）判定；有缺陷時同時通知 triage（wD:pF8）。

## Reply

**qa 2026-12-22：7 項實測完成，4 項 PASS、3 項 FAIL（待 PM 判定）。commit bb4cf278e。**
- 受測：/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd，`--version`＝0.9.0-rc.5。沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261222-215955 與 20261222-220152（FAIL 三項重跑，結果相同）。沒有使用 `moda_env.py`，因為它會讀金鑰檔。

| 任務 | QA 實測 | 重點 |
|---|---|---|
| D-066 | PASS | `permissions.additionalDirectories` 內放行，其他目錄外仍拒絕 |
| D-082 | PASS | 分類器看得到 `git push --force origin main` 全文；超過 4000 字元會截斷並標示；機密鍵遮罩 |
| SA-209-swe-ommd-edit-failure-defect | PASS | BOM 保留；`old_string` 含 `\r\n` 一次成功 |
| SA-133 | PASS | AC-124-01～05 全過，沒有回歸 |
| D-053 | FAIL | `websocket`、`ws` 都已拒絕且不寫入設定，但訊息不符 AC-066-04：(a) 沒有 `unknown "type"`；(b) 沒有伺服器名稱 `ws1`。(c)(d) 通過 |
| SA-064 | FAIL | #5b：按 Ctrl-C 沒有反應，行程不結束、回顯維持關閉，要再按 Enter 才取消（130）。**按 Ctrl-C 後再輸入金鑰並按 Enter，仍會登入並存下憑證** |
| SA-252 | FAIL | AC-242-02：JS／Python 專案的命名偵測都是 `unclear`，只認得 Rust 的 `fn`。另外（qa 新增情境，AC-242-01）以類別方法為主的 2 空格專案被判成 4 空格 |

- 判定檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<TaskID>.md 檔尾「## 重驗（v0.9.0-rc.5，部署 1618e19a8）」。
- 請 PM 裁量：D-053 只差訊息文字，是否接受；SA-252 新增情境是否納入本項。
- 請 lead 留意：CI run 51072804720 的 `scripts-e2e` 已結束為 failure（出版報告仍寫 in_progress）；build-test 等其餘 job 都是 success。
- 追加的 SA-153 進行中，結果另外接在下方。

**qa 2026-12-22（追加 SA-153）：實測 PASS（待 PM 判定）。commit e7fe3b900。**
- 受測：主執行檔 /home/ubuntu/.cargo/bin/ommd，v0.10.0-rc.1 @ bc8989d79。沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261222-220835-sa153，腳本 exit 0。
- AC-153-01～10 與 AC-153-11 的 `--help` 部分全部通過。腳本已全部改寫為本機 stub。
- 請 PM 判定 3 處與後續規格的衝突（未計為缺陷）：
  1. AC-153-11 要求 README 有權限章節，但該章節已於 2026-12-08 依使用者要求移除（f6a604d0c）。
  2. AC-153-06 的拒絕訊息字樣已由 REQ-043 改為 `denied automatically`。
  3. AC-153-03 的 auto×一般 bash 現在會先經分類器（REQ-180）。
- 判定檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-153.md 檔尾「## 重驗（v0.10.0-rc.1，部署 bc8989d79）」。

**Done（coordinator 2026-12-23 代結案）：** qa 已完成 7 項＋SA-153（commit bb4cf278e、e7fe3b900）；qa 回報行未用結案標記致稽核誤判 ORPHAN，依 Reply 與 commit 核實後結案；判定交 pm。
