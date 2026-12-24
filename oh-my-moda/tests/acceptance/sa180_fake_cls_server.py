"""SA-180.sh 用的假模型端點（Anthropic Messages API，只聽 127.0.0.1 的空埠）。

環境變數：
  CLS_SCENARIO  分類器請求的回應：
                  allow       回 "allow"（AC-180-01／02／03／08／09）
                  deny        回 "deny"（AC-180-07）
                  503         回 HTTP 503（AC-180-04／07）
                  hang        收下請求後不回應（AC-180-06）
                  nonexistent 同 allow；AC-180-05 靠「不在清單內的模型一律 404」
  MAIN_MODEL、CLS_MODEL  端點提供的兩個模型；其他模型名一律回 404
  PORT_FILE     啟動後寫入實際埠號
  LOG_FILE      每個 POST 一行 JSON：model、classifier、tool_result（最後訊息的工具結果，沒有則為 null）

分類器請求以提示開頭句辨識。不可只比對 "permission classifier"：D-070 起拒絕訊息也含這個詞，
會隨 tool_result 進入主對話請求。
主對話：最後訊息含 tool_result 就回文字 SA180-TURN-DONE，否則要求執行 bash `echo hello > sa180-out.txt && cat sa180-out.txt`（寫入需分類器）。
"""
import http.server
import json
import os
import time

SCENARIO = os.environ["CLS_SCENARIO"]
MODELS = (os.environ["MAIN_MODEL"], os.environ["CLS_MODEL"])
LOG_FILE = os.environ["LOG_FILE"]
CLASSIFIER_PROMPT = b"You are a permission classifier"


def tool_result_text(request):
    """最後一則訊息的 tool_result 文字；沒有 tool_result 時回 None。"""
    content = (request.get("messages") or [{}])[-1].get("content")
    if not isinstance(content, list):
        return None
    for block in content:
        if isinstance(block, dict) and block.get("type") == "tool_result":
            inner = block.get("content")
            if isinstance(inner, list):
                inner = "".join(b.get("text", "") for b in inner if isinstance(b, dict))
            return str(inner)
    return None


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def send_json(self, obj, code=200):
        body = json.dumps(obj).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def send_error_json(self, code, kind, message):
        self.send_json({"type": "error", "error": {"type": kind, "message": message}}, code)

    def do_GET(self):
        data = [{"id": m, "type": "model", "display_name": m} for m in MODELS]
        self.send_json({"data": data, "has_more": False})

    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        request = json.loads(raw)
        model = request.get("model", "")
        classifier = CLASSIFIER_PROMPT in raw
        result = tool_result_text(request)
        with open(LOG_FILE, "a") as f:
            f.write(json.dumps({"model": model, "classifier": classifier,
                                "tool_result": result and result[:200]}, ensure_ascii=False) + "\n")
        if model not in MODELS:
            return self.send_error_json(404, "not_found_error", "model not found: " + model)
        if classifier and SCENARIO == "503":
            return self.send_error_json(503, "api_error", "service unavailable")
        if classifier and SCENARIO == "hang":
            time.sleep(120)
            return None
        if classifier:
            block = {"type": "text", "text": "deny" if SCENARIO == "deny" else "allow"}
        elif result is not None:
            block = {"type": "text", "text": "SA180-TURN-DONE"}
        else:
            block = {"type": "tool_use", "id": "toolu_sa180", "name": "bash", "input": {"command": "echo hello > sa180-out.txt && cat sa180-out.txt"}}
        return self.send_message(model, block, bool(request.get("stream")))

    def send_message(self, model, block, stream):
        is_text = block["type"] == "text"
        stop = "end_turn" if is_text else "tool_use"
        base = {"id": "msg_sa180", "type": "message", "role": "assistant", "model": model, "stop_sequence": None}
        if not stream:
            return self.send_json(dict(base, content=[block], stop_reason=stop,
                                       usage={"input_tokens": 1, "output_tokens": 1}))
        if is_text:
            start = {"type": "text", "text": ""}
            delta = {"type": "text_delta", "text": block["text"]}
        else:
            start = dict(block, input={})
            delta = {"type": "input_json_delta", "partial_json": json.dumps(block["input"])}
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.end_headers()
        self.close_connection = True
        for event in (
            {"type": "message_start", "message": dict(base, content=[], stop_reason=None,
                                                      usage={"input_tokens": 1, "output_tokens": 0})},
            {"type": "content_block_start", "index": 0, "content_block": start},
            {"type": "content_block_delta", "index": 0, "delta": delta},
            {"type": "content_block_stop", "index": 0},
            {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None},
             "usage": {"output_tokens": 1}},
            {"type": "message_stop"},
        ):
            self.wfile.write(("event: %s\ndata: %s\n\n" % (event["type"], json.dumps(event))).encode())
            self.wfile.flush()
        return None


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
with open(os.environ["PORT_FILE"], "w") as port_file:
    port_file.write(str(server.server_address[1]))
server.serve_forever()
