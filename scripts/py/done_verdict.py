#!/usr/bin/env -S python3 -I
"""每日 Done 稽核（scripts/done-audit.sh）⑦ 驗收判定，含多條版本線（2026-12-23 DONE-AUDIT-release-lines）。

起因：SA-091、SA-221 驗收檔最後一段是 v0.8.0 線重驗 FAIL（修正沒帶入該線），PM 在同一段判定
  「v0.9.0 起 PASS、v0.8.0 列已知限制」，最後一行仍是 ACCEPTANCE FAIL → ⑦ ❌（lead 裁決維持 Done）。

用法：done_verdict.py --root R [--why] <ID>
  印 main 上驗收檔（docs/acceptance/<ID>.md，兩種前綴）最新一輪的判定（同 lib-roles.sh acc_verdict／acc_stale.verdict）：
  PASS／FAIL；沒有判定或撤回 → 不印。exit 0。
  判定為 FAIL 時看最後一個「PM 判定」段（`##`／`###` 標題含「PM 判定」起到檔尾）：段內有帶版本號（v<X.Y.Z>）且含 PASS 的行，
  帶版本號且含 FAIL 的行，且每個 FAIL 版本都低於最高的 PASS 版本（舊版本線 FAIL、PM 已判定後續版本 PASS）→ 印 PASS。
  沒有判定時（2026-12-24 DONE-AUDIT-old-branches 第 3 項；SA-200、D-023：PM 判定 PASS 後 qa 對同一部署 commit 又補一段重驗）：
  最新「## 重驗」段沒有判定行、qa 實測結果是 PASS、部署 commit（段內第一個「部署 ommd [版本] @ <hash>」，前綴相符）
  與前一輪相同，且前一輪判定（遞迴同本規則）為 PASS → 印 PASS。qa 結果 FAIL、部署 commit 不同或記不到 → 照舊不印。
  --why：多印一行依據。
"""
import argparse
import os
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import acc_stale  # noqa: E402
import pr_lib as L  # noqa: E402

PM_RE = re.compile(r"(?m)^#{2,3} .*PM 判定")
VER_RE = re.compile(r"\bv(\d+)\.(\d+)\.(\d+)")
DEPLOY_RE = re.compile(r"部署\s*`?ommd`?[^@\n]*@\s*`?([0-9a-f]{7,40})\b")   # 允許「部署 ommd v0.10.0-rc.6 @ c840e208b」
QA_RE = re.compile(r"(?m)^\s*\**QA (?:實測|重驗)\**\s*[:：]\s*\**(PASS|FAIL)")


def pm_section(text):
    ms = list(PM_RE.finditer(text))
    return text[ms[-1].start():] if ms else ""


def versions(lines, word):
    return [tuple(map(int, v)) for ln in lines if word in ln and "ACCEPTANCE" not in ln for v in VER_RE.findall(ln)]


def later_line_pass(text):
    """舊版本線 FAIL、後續版本 PASS → 說明；否則 None。"""
    lines = pm_section(acc_stale.latest_round(text)).splitlines()[1:]   # 標題行的版本號不算
    f, p = versions(lines, "FAIL"), versions(lines, "PASS")
    if f and p and max(f) < max(p):
        v = ".".join(map(str, max(p)))
        return f"PM 判定 v{v} PASS；較舊版本線 FAIL（" + "、".join(sorted({"v" + ".".join(map(str, x)) for x in f})) + "）"
    return None


def deploy_of(round_text):
    m = DEPLOY_RE.search(round_text)
    return m.group(1) if m else None


def same_commit_pass(text):
    """最新重驗段無判定、qa PASS、部署 commit 與前一輪相同且前一輪判定 PASS → 說明；否則 None。"""
    ms = list(acc_stale.REDO_RE.finditer(text))
    if not ms or acc_stale.last_verdict(text):
        return None
    last, prev = text[ms[-1].start():], text[:ms[-1].start()]
    qa = QA_RE.findall(last)
    a, b = deploy_of(last), deploy_of(acc_stale.latest_round(prev))
    if not qa or qa[-1] != "PASS" or not a or not b or not (a.startswith(b) or b.startswith(a)):
        return None
    if text_verdict(prev)[0] != "PASS":
        return None
    return f"前一輪 PM 判定 PASS；qa 對同一部署 commit {a} 補測 PASS"


def text_verdict(text):
    """驗收檔全文 → (判定或 None, 依據)。"""
    v = acc_stale.verdict(text)
    if v == "FAIL":
        why = later_line_pass(text)
        if why:
            return "PASS", why
    if v is None:
        why = same_commit_pass(text)
        if why:
            return "PASS", why
    return v, "最新一輪判定行"


def verdict(ctx, i):
    """→ (判定或 None, 依據)。"""
    text = acc_stale.main_text(ctx, i)
    if text is None:
        return None, "main 沒有驗收檔"
    return text_verdict(text)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--why", action="store_true")
    ap.add_argument("task_id")
    a = ap.parse_args(argv)
    v, why = verdict(L.Ctx(a.root), a.task_id)
    if v:
        print(v)
        if a.why:
            print(why)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
