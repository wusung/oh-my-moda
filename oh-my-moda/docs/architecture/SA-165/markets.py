"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
M='/etc/claude-code'; os.makedirs(M,exist_ok=True)
def run(label,managed):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); os.makedirs('/tmp/c/mk/.claude-plugin'); os.makedirs('/tmp/c/mk/p/.claude-plugin')
    json.dump({'name':'mk','owner':{'name':'o'},'plugins':[{'name':'p','source':'./p'}]},open('/tmp/c/mk/.claude-plugin/marketplace.json','w'))
    json.dump({'name':'p'},open('/tmp/c/mk/p/.claude-plugin/plugin.json','w'))
    open(M+'/managed-settings.json','w').write(json.dumps(managed))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    def c(*a):
        r=subprocess.run([exe,*a],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
        return r.returncode,' '.join((r.stdout+' '+r.stderr).split())
    R.clear(); a=c('plugin','marketplace','add','/tmp/c/mk'); i=c('plugin','install','p@mk'); p=c('-p','go')
    print(f"{label:52} add={a[0]} install={i[0]} -p={p[0]}",flush=True)
    print('      add:',a[1][:330])
    if p[1]!='ANSWER': print('      -p:',p[1][:330])
run('無 managed 鍵',{})
allow=[{'source':'directory','path':'/tmp/c/mk'}]; other=[{'source':'github','repo':'a/b'}]
for k in ('strictKnownMarketplaces','blockedMarketplaces'):
    for v in (allow,other,[],'x','',5,0,True,False,{},None,[5],['x'],other+[5],[{'source':'nosuch'}]): run(f'{k}={json.dumps(v)}',{k:v})
for v in ('x',5,[],None,{'a':5}): run(f'extraKnownMarketplaces={json.dumps(v)}',{'extraKnownMarketplaces':v})
os._exit(0)
