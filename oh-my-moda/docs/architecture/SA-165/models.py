"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; MOD=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); MOD.append(b.get('model'))
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
M='/etc/claude-code'; os.makedirs(M,exist_ok=True)
def one(managed,args):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w')
    if managed is not None: open(M+'/managed-settings.json','w').write(json.dumps(managed))
    elif os.path.exists(M+'/managed-settings.json'): os.remove(M+'/managed-settings.json')
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    R.clear(); MOD.clear()
    r=subprocess.run([exe,'-p','go',*args],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    return f"rc={r.returncode} model={MOD[0] if MOD else None}", ' '.join((r.stderr or ('' if MOD else r.stdout)).split())
def run(label,managed):
    res=[one(managed,a) for a in ((),('--model','sonnet'),('--model','haiku'),('--model','opus'))]
    print(f"{label:40} 預設[{res[0][0]}] sonnet[{res[1][0]}] haiku[{res[2][0]}] opus[{res[3][0]}]",flush=True)
    seen=[]
    for n,(_,e) in zip(('預設','sonnet','haiku','opus'),res):
        if e and e not in seen: seen.append(e); print(f"      {n}: {e[:420]}",flush=True)
run('無 managed',None)
for k in ('availableModels','deniedModels'):
    for v in (['haiku'],['opus'],[], 'haiku','opus',5,0,True,False,{},{'haiku':True},None,['haiku',5],[5]): run(f'{k}={json.dumps(v)}',{k:v})
os._exit(0)
