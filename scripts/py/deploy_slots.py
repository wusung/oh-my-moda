"""並行槽部署紀錄與未結案 qa 單（deploy_contains.py --any-slot 用；DEPLOYED-PRECHECK-side-slot 2026-12-23）。

起因：推進器規則 6 只核對主執行檔，SA-100／SA-102／SA-111（v0.8.0-rc.16 並行槽）、SA-064／D-137（v0.9.0-rc.8 並行槽）
  已部署在並行槽、Deployed 正確，卻被推 lead「改回 In Progress」；照原流程派 qa 又會測到主執行檔（舊程式）而假 FAIL。

slots(ctx, lines_dir)：<lines_dir>/v<X.Y.Z>/deployed.json，驗證同 lib-release.sh stamp_ok（紀錄可被寫入，不可信）：
  semver 是 rc 格式、v<semver> tag 與 hash 指向同一 commit、目錄名＝v<X.Y.Z>、bin 只允許 [a-z0-9-]；
  執行檔＝<lines_dir>/v<X.Y.Z>/bin/<bin>（由版號推導，不用紀錄的 path 欄）。新版號在前。
open_qa(handoff_dir, i, slot_dir)：handoff/*-qa.md（ACCEPT-procedure-qa.md 除外）內容含 ID（邊界精確）、含該槽目錄
  `lines/v<X.Y.Z>/`（寫明以該槽執行檔驗收），且 `## Reply` 之後沒有 close_marker.CLOSE_RE 結案標記 → 該檔路徑。
"""
import json
import re
from pathlib import Path

import close_marker
import deploy_picks

RC = re.compile(r"^([0-9]+\.[0-9]+\.[0-9]+)-rc\.[0-9]+$")
HASH = re.compile(r"^[0-9a-f]{7,40}$")
BIN = re.compile(r"^[a-z0-9-]+$")
REPLY = re.compile(r"^##\s*Reply\b.*$", re.M)


def _rev(ctx, x):
    rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{x}^{{commit}}")
    return o.strip() if rc == 0 else None


def _key(sv):
    return tuple(int(x) for x in re.findall(r"[0-9]+", sv))


def slots(ctx, lines_dir):
    """→ [(semver, 部署 commit 40 位, 執行檔絕對路徑, 槽目錄名 v<X.Y.Z>)]，新版號在前；不通過驗證的槽略過。"""
    out = []
    for dj in sorted(Path(lines_dir).glob("v*/deployed.json")):
        try:
            d = json.loads(dj.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if not isinstance(d, dict):   # 非物件 JSON（[]、null、42）：略過該槽，不影響其他槽（PR-805 review）
            continue
        sv, h, b = str(d.get("semver") or ""), str(d.get("hash") or ""), str(d.get("bin") or "ommd")
        m = RC.match(sv)
        if not (m and HASH.match(h) and BIN.match(b)) or dj.parent.name != f"v{m.group(1)}":
            continue
        c = _rev(ctx, h)
        if not c or _rev(ctx, f"refs/tags/v{sv}") != c:
            continue
        out.append((sv, c, str(dj.parent.resolve() / "bin" / b), dj.parent.name))
    return sorted(out, key=lambda s: _key(s[0]), reverse=True)


def open_qa(handoff_dir, i, slot_dir):
    """涵蓋任務 i、以槽 slot_dir（v<X.Y.Z>）驗收、未結案的 qa 單 → 路徑；沒有 → None。"""
    pat = deploy_picks.id_re(i)
    for f in sorted(Path(handoff_dir).glob("*-qa.md")):
        if f.name == "ACCEPT-procedure-qa.md":
            continue
        try:
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        m = REPLY.search(text)
        body, reply = (text[:m.start()], text[m.end():]) if m else (text, "")
        if pat.search(body) and f"lines/{slot_dir}/" in body and not close_marker.CLOSE_RE.search(reply):
            return str(f)
    return None
