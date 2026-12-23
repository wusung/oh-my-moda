#!/usr/bin/env -S python3 -I
"""本線 PM 判定 PASS（promote_gate.py 主線；2026-12-23 RELEASE-backport-ids Scope 2，handoff/RELEASE-backport-ids-coordinator.md）。

起因：D-180 兩條線分開驗收。v0.10.0-rc.6 的回移已由 PM 判定 PASS（docs/acceptance/D-180.md「## PM 判定（…，v0.10.0-rc.6 c840e208b）」），
  但 backlog 是 In Progress（main 那份等 v0.11.0），門檻只看 backlog 狀態 → 永遠 WAIT；不能靠改 backlog 狀態繞過。
規則（只讀 <ref> 上已 commit 的驗收檔 <backlog 上兩層>/acceptance/<ID>.md；測試可用 --acceptance <目錄> 改讀檔案系統）：
  1. 以「## 」標題切段；標題中寫到本線 rc（`v<X.Y.Z>-rc.N`，X.Y.Z＝本線）的段落才算「適用本線」。
  2. 取最後一個適用本線的段落：須是「## PM 判定」段，段內最後一個判定行 `ACCEPTANCE PASS|FAIL|WITHDRAWN` 是 PASS。
     之後 qa 對本線重驗（「## 重驗（v<X.Y.Z>-rc.M …）」）、PM 撤回或改判 FAIL → 最後一段不是 PASS → 不放行。
  3. 標題寫到的本線 rc 中，至少一個的 tree 與受檢 rc 相同（同一 rc，或 tree 相同的 rc，同 promote_carry「tree 相同沿用」）；
     標題另寫了 commit（7～40 位 hex）時，須是該 rc commit 或部署 hash 的前綴（寫錯 rc 不放行）。
  4. 符合 → 該任務視同已判定，不看 backlog 狀態與判定時間（PM 判定段寫明 rc，rc tag 在部署 PASS 後才建）。
  沒有驗收檔、沒有適用本線的段落、最後一段不是 PM 判定或不是 PASS → 不放行（照 backlog 判斷，未判定仍 WAIT）。
"""
import os
import re
import subprocess

RC_RE = re.compile(r"\bv(\d+\.\d+\.\d+)-rc\.(\d+)\b")
HEX_RE = re.compile(r"(?<![0-9A-Za-z])(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}(?![0-9A-Za-z])")
VERDICT_RE = re.compile(r"(?m)^\s*ACCEPTANCE (PASS|FAIL|WITHDRAWN)\b")


def sections(text):
    """→ [(標題列, 段落內容)]，以行首「## 」切（「### 」等小節屬上一段）。"""
    out, head, body = [], None, []
    for ln in text.splitlines():
        if ln.startswith("## "):
            if head is not None:
                out.append((head, "\n".join(body)))
            head, body = ln, []
        elif head is not None:
            body.append(ln)
    if head is not None:
        out.append((head, "\n".join(body)))
    return out


def line_pass(text, line):
    """→ (標題寫到的本線 rc tag 清單, 標題的 hex 清單)；不符規則 1、2 → None。"""
    last = None
    for head, body in sections(text):
        rcs = [f"v{v}-rc.{n}" for v, n in RC_RE.findall(head) if v == line]
        if rcs:
            last = (head, body, rcs)
    if not last or not last[0].startswith("## PM 判定"):
        return None
    v = VERDICT_RE.findall(last[1])
    if not v or v[-1] != "PASS":
        return None
    return last[2], HEX_RE.findall(last[0])


def _rev(repo, spec):
    p = subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", spec], capture_output=True, text=True, check=False)
    return p.stdout.strip() if p.returncode == 0 else ""


def _text(repo, ref, rel, accdir, t):
    if accdir:
        try:
            with open(os.path.join(accdir, f"{t}.md"), encoding="utf-8", errors="replace") as f:
                return f.read()
        except OSError:
            return ""
    p = subprocess.run(["git", "-C", repo, "show", f"{ref}:{rel}/{t}.md"], capture_output=True, text=True, errors="replace", check=False)
    return p.stdout if p.returncode == 0 else ""


def passed(repo, line, rc, hsh, tasks, backlog_path, ref="main", accdir=None):
    """→ {任務: 說明}：本線已有 PM 判定 PASS 的任務（規則見檔頭）。"""
    rel = os.path.join(os.path.dirname(os.path.dirname(backlog_path)), "acceptance")
    tree = _rev(repo, f"{rc}^{{tree}}")
    out = {}
    for t in tasks:
        r = line_pass(_text(repo, ref, rel, accdir, t), line)
        if not r or not tree:
            continue
        rcs, hexes = r
        for x in rcs:
            c = _rev(repo, f"{x}^{{commit}}")
            if not c or _rev(repo, f"{x}^{{tree}}") != tree:
                continue
            if hexes and not any(c.startswith(h) or (x == rc and hsh and (hsh.startswith(h) or h.startswith(hsh))) for h in hexes):
                continue
            out[t] = f"本線 PM 判定 PASS（{x}{'' if x == rc else f'，tree 同 {rc}'}）"
            break
    return out
