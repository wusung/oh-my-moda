"""SA-448：-p 未知斜線命令提醒的觸發邊界。"""
import json,os,sys,subprocess,threading,re
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'): REQ.setdefault(k,[]).append(b['messages'])
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
C=[('基本','/zzz a'),('只有命令','/zzz'),('不在開頭','hey /zzz a'),('前置空白','  /zzz a'),('前置換行','\n/zzz a'),('第二行','hi\n/zzz a'),('絕對路徑','/usr/bin/env is what?'),('路徑不存在','/no/such/file explain'),('單段路徑存在','/usr 是什麼'),('單段路徑後接換行','/zzz\nmore'),('僅斜線','/'),('斜線空白','/ hello'),('雙斜線','// comment'),('區塊註解','/* c */'),('大寫','/ZZZ a'),('含點','/zzz.md a'),('含冒號','/zzz:sub a'),('含底線數字','/zz_9-a b'),('中文','/中文 指令'),('全形','／zzz a'),('結尾標點','/zzz, please'),('正規表示式','/ab+c/g matches?'),('已知命令大寫','/Init'),('驚嘆號','!zzz')]
def run(i):
    n,t=C[i]; k=str(i); d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h); os.makedirs(w)
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p',t],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=90)
    msgs=REQ.get(k,[]); a=json.dumps(msgs,ensure_ascii=False)
    return f'{n:10} {t!r:28} rc={r.returncode} 模型請求={len(msgs)} 提醒={"no command with that name" in a} stdout={r.stdout.strip()[:110]!r}'
with ThreadPoolExecutor(8) as p: print('\n'.join(p.map(run,range(len(C)))))
sys.stdout.flush(); os._exit(0)
