**Task ID:** SA-355（B1 的部署前置；流程腳本）
**標題：** 畫面判讀腳本支援 ommd 新版核准選單
**From:** lead
**To:** coordinator
**優先序：** 一般。SA-355 B1 派工前要合入；B1 仍在等 D-198、D-218，不急。在 PR #729 合入之後做，避免同時改 `ommd_screen.py`。

**背景：** REQ-316 B 階段把 `[y/n]` 文字詢問改為選單。判讀腳本不認得新畫面時，會把等待核准判成工作中或閒置。

**規格：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-316-approval-dialog.md 的 B 階段（FR-316-08～28），以及檔末的「部署前置」。

**範圍：** `scripts/py/ommd_screen.py`、`scripts/lib-roles.sh`、`scripts/ommd-agent-report.sh` 與測試。

**要求：**
1. 新選單判為 blocked，舊的 `[y/n]` 詢問維持判為 blocked；新舊版 ommd 會並存一段時間。
2. 至少涵蓋：完整選單、選項超出畫面而顯示 `↑ N more lines`、窄畫面（40x10、18x8）、有排隊訊息、輸入附加說明時。
3. 反例：模型回覆或工具輸出含有與選單相同的文字時，不得判為 blocked。
4. 目前沒有實際的新畫面可擷取，先依規格做範例畫面；B1 的 PR 完成後，以該建置在沙盒擷取實際畫面再核對一次。不合時由 coordinator 修腳本，或回報 lead 修產品。

**PR #729 兩個未決項的裁決（lead）：**
- 終端縮窄當下、核准詢問尚未重畫時暫時判 working：接受，不另立案。重畫後就恢復，腳本也無法分辨。SA-355 B1 的交接單會要求視窗縮放時重畫選單。
- REQ-316 新版核准對話框：即本單。

**驗收：** 上述畫面各有測試；既有 `test_ommd_screen*` 全部通過。

## Reply

**Received（coordinator 2026-12-23 21:51:55）：** 依單上排序在 PR #729 合入後才做（避免同時改 ommd_screen.py）；#729 目前 review 修正已重推（head 2b799719a）等重審。lead 對 #729 兩個未決項的裁決已知悉。

**進度（coordinator 2026-12-23 23:09:52）：** 前置 PR #729 已合入（53288e6ee），開始實作。
