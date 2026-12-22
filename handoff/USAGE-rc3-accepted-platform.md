**Task ID:** USAGE-rc3-accepted（v0.10.0-rc.3 驗收通過，更新 usage.md）
**From:** rel-pm
**To:** platform
**Assignee:** platform
**優先序：** 中。不擋公告。

**Background：** PM 於 2026-12-23 判定 v0.10.0-rc.3（210630c58）的 D-125、D-128、D-137、D-086、D-052、D-123、SA-064、D-079 驗收通過，見 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/` 各檔最後一段。`docs/usage.md` 仍有多處寫 rc.3「待驗收」。

**Scope：** 只改 `docs/usage.md`（repo 根目錄那份）。行號以 2026-12-23 02:50 的 main 為準。

1. **D-123（第 560 行）：** 刪去「v0.10.0-rc.3 待驗收」。
2. **SA-064（第 652 行）：** v0.10.0-rc.3 改為已修正並驗收通過。
3. **D-079（第 1903 行與範例的備份步驟）：** 警告只保留 v0.10.0-rc.1～2；rc.3 改為已修正並驗收通過，不再要求先備份。
4. **auto mode（第 2185、2189、2248 行，以及 D-128 一節的「注意」）：** 不適合使用 auto mode 的範圍由 v0.10.0-rc.1～3 改回 v0.10.0-rc.1～2。其他舊版的提醒與「不要改用 `acceptEdits`」保留。
5. **新增 auto mode 限制（D-105）：** 部分模型判定時只輸出思考內容、沒有文字，v0.10.0-rc.3 起這時不會自動放行：`-p` 會全部拒絕，互動模式會逐次詢問。
6. **互動模式輸入（SA-210 一節）：** 補一句限制：輸入列不能用左右鍵、Home、End 移動游標（SA-303）。
7. **plan 模式與 `--permission-prompts` 相關段落（SA-203、SA-043、D-057、D-070）：** 加安全提醒：plan 模式不要同時使用 `--permission-prompts auto`，命令與寫檔會直接執行。需要 plan 模式時，請移除這個已棄用的旗標。三線都受影響，尚無修正版（D-162）。若有範例同時使用兩者，請改掉。

**Acceptance Criteria：** `rg -n 'rc\.3.*待驗收|還沒通過驗收' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 沒有輸出；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.10.0-rc.3 --dry-run` 最後一行是 `ANNOUNCE OK`。兩者輸出貼在 Reply。

**Notes：** 不需重送公告，rel-pm 已處理。

## Reply

七項都已更新（commit fde8adba0）。

- `rg -n 'rc\.3.*待驗收|還沒通過驗收'`：沒有輸出
- 預演最後一行：`ANNOUNCE OK v0.10.0-rc.3 → wD:p12（dry-run，未送出）`

D-162 的完整提醒放在 SA-203 一節，SA-043、D-057、D-070 放簡短版並指向該節；沒有範例同時使用 plan 與 `--permission-prompts auto`。沒有重送公告。

**Done：** 2026-12-23 02:54
