"""D-400：WebFetch 詢問畫面。"""
import json,os,shlex,subprocess,sys,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path and any(t['name']=='WebFetch' for t in b.get('tools',[])) and 'tool_result' not in json.dumps(b['messages']): call={'url':C['url'],'prompt':'summarize it'}
        blk={'type':'tool_use','id':'t1','name':'WebFetch','input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call)} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def run(n,url,cols=120):
    C['url']=url; h=f'/tmp/h{n}'; w=f'/tmp/w{n}'; os.makedirs(h+'/.claude'); os.makedirs(w)
    json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    json.dump({'skipWebFetchPreflight':True},open(h+'/.claude/settings.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','ENABLE_TOOL_SEARCH':'false','CLAUDE_CODE_MAX_RETRIES':'0'}
    def tm(*a): return subprocess.run(['tmux','-u','-S',h+'/t.sock','-f','/dev/null',*a],env=env,capture_output=True,text=True).stdout
    tm('new-session','-d','-x',str(cols),'-y','40','-c',w,shlex.join(['env','-i',*[f'{k}={v}' for k,v in env.items()],exe,'--permission-mode','default'])); time.sleep(5)
    tm('send-keys','-l','go'); time.sleep(1); tm('send-keys','Enter'); time.sleep(7)
    out=tm('capture-pane','-p'); print(f'===== url={url} cols={cols}'); L=out.rstrip().split('\n'); 
    k=next((i for i,l in enumerate(L) if '● ' in l),0); print('\n'.join(l.rstrip() for l in L[k:]),flush=True); tm('kill-server')
run(1,'https://docs.example.com/a/b?q=1')
run(2,'https://user@sub.example.com:8443/path')
run(3,'https://xn--80ak6aa92e.com/'+'x'*200,80)
run(4,'http://93.184.216.34/p')
os._exit(0)
