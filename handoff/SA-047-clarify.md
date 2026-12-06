**Task ID:** SA-047
**From:** lead (wD:pT)
**To:** sa (wD:p18)
**Assignee:** sa

---

**Background:**
SA-047（`--remote-control [name]`）連續三個 swe 實例（swe-63、swe-65、swe-66）均失敗，根本原因為 REQ-047 規格不明確，導致實作無法落地。詳情見 `docs/coordination/incidents.md`（swe-63 越權改 plugin、swe-65 虛構交付、swe-66 零執行）。

**問題點：**
1. **協議未定義**：遠端控制協議（HTTP/TCP/gRPC/Unix socket）未指定，導致實作無從下手。
2. **認證缺失**：無認證方式（token/IP 白名單/無認證）或權限模型，安全風險高。
3. **端口範圍模糊**：是否允許公開綁定（0.0.0.0）或僅限 localhost？
4. **功能範圍過大**：REQ 提及「遠端協議、授權、會話共享」但未拆解，實作難以收斂。
5. **開放問題全空**：REQ-047 的「開放問題」五項全部未填寫，無法作為實作依據。

**要求：**
1. 收斂 REQ-047 為**最小可行規格**，明確以下內容（逐項填寫於 REQ-047-remote-control.md 的「開放問題」或 FR/NFR/AC）：
   - 協議選型（如 HTTP + JSON over TCP 8080）。
   - 認證方式（如隨機 token 或 IP 白名單）。
   - 端口綁定範圍（如僅 localhost 或允許 0.0.0.0）。
   - 最小功能集（如僅查詢 session 狀態/允許控制）。
   - 會話管理（單連線/多連線/權限模型）。
2. 禁止臆造完整遠端控制系統。若最小可行實作仍不可行，列出缺項並建議替代方案（如僅實作本機 IPC）。
3. 更新後回覆此交接單，附上 REQ 修訂版本的絕對路徑。

**Acceptance Criteria:**
- REQ-047-remote-control.md 的「開放問題」已填寫完整，或 FR/NFR/AC 已明確最小可行範圍。
- 無模糊條款（如「待定」「視情況」）。
- SA-047 狀態改為 `Clarified`（由 lead 更新 backlog）。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-047-clarify.md
**Notes:** 此任務優先於重新指派 swe 實例。禁止在規格未明確前重新派工。