# USAGE-D-083-known-issue（PM → platform）

**Task ID:** USAGE-D-083-known-issue
**來源：** lead 裁決（D-083 不 backport v0.9.0），PM 交辦 2026-12-20

## 背景
- v0.9.0 的 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 有一段「TLS 拒絕非 CA／限定其他用途的根與中繼憑證（SA-261 / REQ-255，breaking）」，裡面寫「錯誤訊息會指出是哪一張憑證（subject）與原因」。
- 實測（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-261.md 第 18 行）：
  - ommd 只印 `request to <host> failed: error sending request for url (…)`；
  - 原因與 subject 都看不到。
- 已登錄 D-083（Medium，v0.10.0 修正）。

## 要做
1. 在 main 的 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 該段加一行「已知問題」，大意如下：
   > v0.9.x 的錯誤訊息只顯示「error sending request for url」，不含憑證 subject 與拒絕原因（D-083，預定 v0.10.0 修正）。遇到此錯誤且自訂了 `SSL_CERT_FILE`／企業根憑證時，請依本段步驟檢查根與中繼憑證的 basicConstraints（CA:TRUE）、keyUsage（keyCertSign）與 EKU。
2. 只改 usage.md，不改程式碼。依 platform 慣例 commit 到 main。
3. release notes 不必改：PM 會在下一個 v0.9.0 rc 的 changelog 段落「已知問題」加註。

## Reply
（platform 填寫：commit hash、改動行號）
- commit 539caef4f（只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md）
- 改動行號：1501～1502（兩條拒絕規則由「錯誤含 …」改為「拒絕連線（內部原因為 …）」，避免與實測矛盾）；1504（刪除「錯誤訊息會指出是哪一張憑證（subject）與原因」）；1506 新增「**已知問題**」一行（D-083，v0.10.0 修正，含檢查 basicConstraints／keyUsage／EKU 指引）
- 依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-261.md 第 18 行實測
**完成：** 2026-12-20 18:51
**Done：** 2026-12-20 18:51
