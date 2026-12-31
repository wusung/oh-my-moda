"""SA-438／D-397 共用：loopback stub、隔離 HOME、tmux 驅動。只在 bwrap（根唯讀、/tmp 可寫、斷網）內執行。"""
import json,os,shlex,subprocess,sys,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path and any(t['name']=='Write' for t in b.get('tools',[])):
            m=json.dumps(b['messages'],ensure_ascii=False)
            if 'DOWRITE:' in m and '"tool_result"' not in m:
                call={'file_path':m.split('DOWRITE:')[-1].split('.txt')[0]+'.txt','content':'x'}
        blk={'type':'tool_use','id':f'toolu_{time.time_ns()}','name':'Write','input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call)} if call else {'type':'text_delta','text':'ok'}
        msg={'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}
        if b.get('stream'):
            ev=[('message_start',{'message':msg}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
            x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode(); ct='text/event-stream'
        else:
            x=json.dumps(dict(msg,content=[{'type':'text','text':'ok'}],stop_reason='end_turn')).encode(); ct='application/json'
        self.send_response(200); self.send_header('content-type',ct); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
class Case:
    def __init__(self,tag,trusted=True,user=None,project=None,local=None,legacy=False,git=True):
        self.h=f'/tmp/c/{tag}/h'; self.w=f'/tmp/c/{tag}/w'; self.tag=tag
        os.makedirs(self.h+'/.claude'); os.makedirs(self.w+'/.claude')
        if git: subprocess.run(['/usr/bin/git','init','-q',self.w])
        for p,v in ((self.h+'/.claude/settings.json',user),(self.w+'/.claude/settings.json',project),(self.w+'/.claude/settings.local.json',local)):
            if v is not None: json.dump(v,open(p,'w'))
        g={'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]}}
        if trusted: g['projects']={self.w:{'hasTrustDialogAccepted':True}}
        if legacy: g['bypassPermissionsModeAccepted']=True
        json.dump(g,open(self.h+'/.claude.json','w'))
        self.env={'HOME':self.h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    def tm(self,*a): return subprocess.run(['/usr/bin/tmux','-u','-S',self.h+'/t.sock','-f','/dev/null',*a],env=self.env,capture_output=True,text=True).stdout
    def start(self,args,wait=5):
        inner=shlex.join(['env','-i',*[f'{k}={v}' for k,v in self.env.items()],exe,*args])
        self.tm('new-session','-d','-x','120','-y','50','-c',self.w,f'{inner}; echo EXIT=$?; sleep 300'); time.sleep(wait)
    def screen(self): return [l.rstrip() for l in self.tm('capture-pane','-p').split('\n') if l.strip()]
    def key(self,*k,wait=3): self.tm('send-keys',*k); time.sleep(wait)
    def type(self,s,wait=4): self.tm('send-keys','-l',s); time.sleep(1); self.key('Enter',wait=wait)
    def kill(self): self.tm('kill-server')
    def run(self,args,stdin=None,timeout=40):
        kw={'input':stdin} if stdin is not None else {'stdin':subprocess.DEVNULL}
        try: r=subprocess.run([exe,*args],cwd=self.w,env=self.env,capture_output=True,text=True,timeout=timeout,**kw); return r.returncode,r.stdout,r.stderr
        except subprocess.TimeoutExpired: return 'timeout','',''
    def settings(self):
        p=self.h+'/.claude/settings.json'; return open(p).read() if os.path.exists(p) else None
def short(c,n=6): return ' ¦ '.join(l.strip()[:150] for l in c.screen()[-n:])
