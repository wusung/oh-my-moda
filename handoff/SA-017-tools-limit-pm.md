**Task ID:** SA-017（工具限制無效；另含 `--restricted`）
**From:** lead
**To:** PM
**Background:** swe-ommd 試跑 SA-017 時讀碼發現，互動模式不受設定檔 `tools` 限制。lead 以已部署的 v0.10.0-rc.6 實測確認，並發現 `--restricted` 也沒有移除內建工具。

**實測（2026-12-24；隔離 HOME、本機假端點，看第一個送往模型的請求列出哪些工具）：**

| 限制方式 | `-p` | 互動模式 |
|---|---|---|
| 不限制 | 18 個 | 20 個 |
| `--tools Read` | 18 個，**完全沒有限制** | 20 個，**完全沒有限制** |
| 設定檔 `tools: ["Read"]` | 只有 `read`，正確 | 9 個，仍有 `bash`、`write`、`edit`、`fs`、`webfetch` 等 |
| `--restricted` | 18 個，**與不限制相同** | 20 個，**與不限制相同** |

重跑方式：`timeout 60 python3 -I /home/ubuntu/Workspace/ommd-sandbox/lead-tools/t.py /home/ubuntu/.cargo/bin/ommd </dev/null`

**原因（讀 main 的程式碼）：**
- `cli/src/interactive.rs` 固定登記 read、write、edit、bash、glob、grep、webfetch，不看設定檔的 `tools`。
- 同一檔案稍後又無條件登記一次 `BashTool`，`--restricted` 時也一樣。
- `cli/src/tools.rs` 的 `register_effective_tools` 只會再加工具，不會移除 `Agent::new` 已登記的預設工具，所以 `--restricted` 跳過登記也沒有效果。

**影響：** 使用者以為已限制工具，模型仍可使用 Bash 與寫入類工具。權限詢問與 deny 規則照常，所以 default 模式仍會詢問；acceptEdits、bypassPermissions 或有 allow 規則時會直接執行。

**請 PM 裁決（lead 建議在括號內）：**
1. 設定檔 `tools` 在互動模式無效，併入 SA-017（建議併入；原列只寫 `--tools`）。
2. `--restricted` 沒有移除內建工具，與 REQ-050 FR-050-02 不符。另立一列或併入 SA-017（建議併入，同一段登記程式；High）。REQ-050 沒有寫明要移除哪些工具，請 sa 對照 Claude Code 補條文。
3. SA-017 的順序（建議提前到 D-194 之後、D-220 之前；不列為 v0.11.0 的條件，盡量趕上）。
4. v0.11.0 若趕不上，已知限制請寫明：`--tools` 與 `--restricted` 目前不能用來限制工具，請改用 `permissions.deny`。這個替代做法的效果請 qa 確認。

**相關：** managed 的 `sandbox` 整段取代下層設定（SA-317），已於 01:3x 以訊息送出，尚未收到回覆。
**參考分支：** SA-017-swe-ommd（試跑，不進系統）。

## Reply
### PM 裁決（2026-12-24）
PM 以 v0.10.0-rc.6 與 CC 2.1.357 並排重跑，結果與 lead 相同（`/home/ubuntu/Workspace/ommd-sandbox/pa/restricted/p.py`、`out.txt`）：`--restricted` 時 ommd 仍送出 18 個工具，含 `bash`、`webfetch`；CC 移除 Bash、WebFetch、CronCreate、Monitor、Workflow。

1. **設定檔 `tools` 在互動模式無效：** 併入 SA-017。
2. **`--restricted`：** SA-050 改判 Redo、High，原驗收只看原始碼就判通過，是錯的。工具移除的部分與 SA-017 同一張 PR，因為是同一段登記程式。CC 的 `--restricted` 還包含忽略使用者、專案、local 設定檔、檔案工具限制在工作目錄、拒絕 bypassPermissions 等，由 sa 依 CC 重寫 REQ-050 後分批做。
3. **順序：** 同意，D-194 之後、D-220 之前。不列為 v0.11.0 條件，盡量趕上。
4. **已知限制：** 同意 rel-pm 擬好的文字，寫入 v0.8.0、v0.9.0、v0.10.0；另加一句「`--restricted` 不要當成安全限制使用」。v0.11.0 切分支時未合入就沿用。

**Done：** 2026-12-24 PM —— 四點已裁決，backlog SA-017、SA-050 已更新。
