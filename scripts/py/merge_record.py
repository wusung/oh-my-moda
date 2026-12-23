#!/usr/bin/env -S python3 -I
"""PR 紀錄（handoff/<TaskID>-merge-platform.md）是否已合入、是否算在處理 Redo（lib-roles.sh merge_facts、redo_handled 共用）。

2026-12-20 SA-096（PR #409）、SA-104（PR #411）：PR 紀錄已有「**已合入：** PR #N <sha>（pr_merge.py）」，
但 merge_facts 以 <TaskID>-* worktree 判定——紀錄上的 worktree 已移除、另一個 Redo worktree 還有 main 以外的 commit
→ 誤回 pending → redo_handled 把 Redo 當成已處理、永遠不派（lead 手動歸檔 cd6116447 解除）。

用法：
  merge_record.py --root <repo> merged <紀錄>
      已合入 → exit 0，印一行理由；否則 exit 1。已合入＝有「**已合入：**」行，或「**Head：**」40 位 sha 已是 main 的祖先
      （PR 以 merge commit 合入時 head 必為 main 祖先；同 ID 的 verify-fail 比紀錄新、或 refail 成立時不用 Head 規則，交 merge_facts 判 fail）。
  merge_record.py --root <repo> refail <紀錄>
      verify-fail 最後退回的 head（最後一個「（head <40 碼>）」）＝紀錄「**Head：**」且非「只改說明已修好」（swe_facts.label_fixed）→ exit 0；否則 exit 1。
      lib-roles.sh merge_facts 在 verify-fail 不比紀錄新時以此補判 fail（2026-12-23 PR-HOLD 審查：退回後 PM／lead 才寫入或移除
      「**暫緩合併：**」行，紀錄 mtime 變新 → 原本改判 pending、推進器規則 10 不再派修；同一 head 已有退回標記時 pr_merge.py／pr_pump.py 不再寫 verify-fail）。
  merge_record.py --root <repo> [--backlog <相對路徑>] [--ref main] handles-redo <TaskID> <紀錄>
      紀錄算在處理這個 Redo → exit 0；否則 exit 1（印理由）。
      不算：已合入（見上）；或紀錄時間（檔案 mtime）早於 backlog 該列「變成 Redo」的時間。
      Redo 時間＝promote_gate.verdicts（<ref> 第一父鏈上狀態變成目前值的 commit 時間）；
      <ref> 上還不是 Redo、工作樹 backlog 已是 Redo（PM 尚未 commit）→ 取 backlog 檔 mtime。查不到 Redo 時間 → 不以時間排除（保守：算在處理）。
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import backlog  # noqa: E402
import promote_gate  # noqa: E402
import swe_facts as SF  # noqa: E402

MERGED_RE = re.compile(r"^\s*\*\*已合入[：:]\*\*\s*(.*\S)", re.M)
HEAD_RE = re.compile(r"^\s*\*\*Head[：:]\*\*\s*`?([0-9a-f]{40})\b", re.M)


def read(p):
    try:
        return Path(p).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


def is_ancestor(root, sha, ref="main"):
    try:
        return subprocess.run(["git", "-C", str(root), "merge-base", "--is-ancestor", sha, ref],
                              capture_output=True, timeout=30, check=False).returncode == 0
    except (OSError, subprocess.TimeoutExpired):
        return False


def verify_fail_of(record):
    return Path(record).with_name(Path(record).name.replace("-merge-platform.md", "-verify-fail.md"))


def refail(record):
    """verify-fail 最後退回的 head＝紀錄 Head 且非「只改說明已修好」→ True（紀錄 mtime 因暫緩行等編輯變新，仍待修）。"""
    vf, h = verify_fail_of(record), HEAD_RE.search(read(record))
    return bool(h) and vf != Path(record) and vf.exists() and SF.rejected_head(vf) == h.group(1) and not SF.label_fixed(vf, Path(record))


def merged(root, record, ref="main"):
    """(True, 理由) 或 (False, "")。"""
    text = read(record)
    m = MERGED_RE.search(text)
    if m:
        return True, f"PR 紀錄已寫「已合入：{m.group(1)}」"
    vf = verify_fail_of(record)
    if vf != Path(record) and vf.exists() and Path(record).exists() and vf.stat().st_mtime > Path(record).stat().st_mtime:
        return False, ""   # 舊批次流程：合入 main 後才驗證，驗證失敗待修 → 交 merge_facts 判 fail
    if refail(record):
        return False, ""   # 退回的 head＝紀錄 Head（紀錄較新只因暫緩行等編輯）→ 交 merge_facts 判 fail
    h = HEAD_RE.search(text)
    if h and is_ancestor(root, h.group(1), ref):
        return True, f"PR 紀錄 Head {h.group(1)[:12]} 已在 {ref}"
    return False, ""


def redo_time(root, task_id, path=backlog.PATH, ref="main"):
    """backlog 該列變成 Redo 的時間（epoch）；不是 Redo 或查不到 → None。"""
    try:
        st, _, t = promote_gate.verdicts(str(root), ref, path, [task_id])[task_id]
    except (promote_gate.GateError, OSError, KeyError):
        st, t = None, None
    if st == "Redo":
        return float(t)
    wt = Path(root) / path
    if backlog.status(read(wt), task_id) == "Redo":
        try:
            return wt.stat().st_mtime
        except OSError:
            return None
    return None


def handles_redo(root, task_id, record, path=backlog.PATH, ref="main"):
    """(True|False, 理由)。"""
    ok, why = merged(root, record, ref)
    if ok:
        return False, why
    try:
        rt = os.stat(record).st_mtime
    except OSError:
        return False, "沒有 PR 紀錄"
    t = redo_time(root, task_id, path, ref)
    if t is not None and rt < t:
        return False, "PR 紀錄早於 backlog 改 Redo"
    return True, "PR 紀錄未合入、不早於改 Redo"


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--backlog", default=backlog.PATH)
    ap.add_argument("--ref", default="main")
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("merged")
    s.add_argument("record")
    s = sub.add_parser("handles-redo")
    s.add_argument("task_id")
    s.add_argument("record")
    s = sub.add_parser("refail")
    s.add_argument("record")
    a = ap.parse_args(argv)
    if a.cmd == "refail":
        return 0 if refail(a.record) else 1
    if a.cmd == "merged":
        ok, why = merged(a.root, a.record, a.ref)
    else:
        ok, why = handles_redo(a.root, a.task_id, a.record, a.backlog, a.ref)
    if why:
        print(why)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
