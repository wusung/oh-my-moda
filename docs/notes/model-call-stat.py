#!/usr/bin/env python3
"""統計 ommd 會話的模型呼叫效率，用來比較提示修改前後（D-336）。

用法：python3 -I model-call-stat.py <會話目錄> [天數，預設 7]
會話目錄通常是 ~/.moda/sessions。只讀檔，只印數字與參數名稱，不印對話內容。
"""
import collections
import json
import statistics
import sys
import time
from pathlib import Path


def tool_calls(entry):
    """一筆回應的（id, 小寫工具名稱, 參數）。"""
    for call in entry.get("tool_calls") or []:
        function = call.get("function") or {}
        args = call.get("arguments") or call.get("args") or function.get("arguments") or {}
        if isinstance(args, str):
            try:
                args = json.loads(args)
            except ValueError:
                args = {}
        name = (call.get("name") or function.get("name") or "").lower()
        yield call.get("id"), name, args if isinstance(args, dict) else {}


def main():
    if len(sys.argv) < 2 or not Path(sys.argv[1]).is_dir():
        sys.exit(__doc__)
    days = float(sys.argv[2]) if len(sys.argv) > 2 else 7
    since = time.time() - days * 86400
    count, tools, limits, sessions = collections.Counter(), collections.Counter(), [], 0
    for path in Path(sys.argv[1]).glob("*.messages.jsonl"):
        if path.stat().st_mtime < since:
            continue
        sessions += 1
        names = {}
        with path.open(errors="replace") as lines:
            for line in lines:
                try:
                    entry = json.loads(line)
                except ValueError:
                    continue
                calls = list(tool_calls(entry))
                if calls:
                    count["responses"] += 1
                    count["multi"] += len(calls) > 1
                    count["todo_only"] += all(name == "todowrite" for _, name, _ in calls)
                for call_id, name, args in calls:
                    names[call_id] = name
                    tools[name] += 1
                    if name == "read" and isinstance(args.get("limit"), (int, float)):
                        limits.append(args["limit"])
                if entry.get("type") == "tool_result" and names.get(entry.get("tool_call_id")) == "edit":
                    count["edits"] += 1
                    count["edit_failed"] += '"success":true' not in str(entry.get("content"))[:200]

    def share(part, whole):
        return f"{count[part]}（{count[part] / count[whole]:.1%}）" if count[whole] else "0"

    print(f"會話 {sessions}，含工具的回應 {count['responses']}，平均每會話 {count['responses'] / max(sessions, 1):.1f}")
    print(f"一次回應多個工具 {share('multi', 'responses')}")
    print(f"只有 todowrite 的回應 {share('todo_only', 'responses')}")
    print(f"Edit 失敗 {share('edit_failed', 'edits')}，共 {count['edits']} 次")
    print(f"read 的 limit 中位數 {statistics.median(limits) if limits else '無'}（{len(limits)} 次有指定）")
    print("工具次數 " + "、".join(f"{name} {n}" for name, n in tools.most_common(12)))


if __name__ == "__main__":
    main()
