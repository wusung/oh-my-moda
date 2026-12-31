"""SA-149：兩個 CC 會話同一沙盒。stub 以 base URL 路徑分辨會話。"""
import json,os,shutil,subprocess,sys,threading,time,shlex,glob,stat
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q={}; R={}; T={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); tag=self.path.split('/')[2]; call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.setdefault(tag,[]).append(b['messages']); T[tag]=b
            if Q.get(tag): call=Q[tag].pop(0)
        blk={'type':'tool_use','id':f'toolu_{tag}{len(R.get(tag,[]))}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER-'+tag}
        ev=[('message_start',{'message':{'id':f'm{tag}{time.time()}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
H='/tmp/c/h'
def fresh(user=None):
    tm('kill-server'); time.sleep(1)
    shutil.rmtree('/tmp/c',True); [shutil.rmtree(p,True) for p in glob.glob('/tmp/cc-*')]
    os.makedirs(H+'/.claude'); os.makedirs('/tmp/c/wa'); os.makedirs('/tmp/c/wb'); open('/tmp/c/wb/a.txt','w').write('FILEBODY')
    json.dump({'skipDangerousModePermissionPrompt':True,**(user or {})},open(H+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True} for w in ('/tmp/c/wa','/tmp/c/wb')}},open(H+'/.claude.json','w'))
    Q.clear(); R.clear(); T.clear()
def env(tag): return {'HOME':H,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def start(tag,name,mode='default',args=()):
    a=['env','-i']+[f'{k}={v}' for k,v in env(tag).items()]+[exe,'--name',name,'--permission-mode',mode,'--debug-file',f'/tmp/c/dbg-{tag}',*args]
    tm('new-session','-d','-s',tag,'-x','150','-y','45','-c',f'/tmp/c/w{tag.lower()[0]}',shlex.join(a)+'; sleep 90')
def screen(tag,n=14): return [l.strip()[:200] for l in tm('capture-pane','-p','-t',tag).splitlines() if l.strip() and set(l.strip())!={'─'}][-n:]
def say(tag,text): tm('send-keys','-t',tag,'-l',text); time.sleep(1); tm('send-keys','-t',tag,'Enter')
def key(tag,*k): tm('send-keys','-t',tag,*k); time.sleep(3)
def results(tag):
    out=[]
    for m in R.get(tag,[])[-1:]:
        for x in m:
            for c in (x['content'] if isinstance(x['content'],list) else []):
                if c.get('type')=='tool_result': out.append(c['content'] if isinstance(c['content'],str) else json.dumps(c['content'],ensure_ascii=False))
    return out
def peer(tag):
    out=[]
    for i,m in enumerate(R.get(tag,[])):
        for x in m:
            for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
                t=c.get('text','') if c.get('type')=='text' else ''
                if ('MSG' in t or 'cross-session' in t.lower() or 'peer' in t.lower()) and '# Environment' not in t and (x['role'],t) not in out: out.append((x['role'],t))
    return out
def send(to,msg,**k): return ('SendMessage',{'to':to,'message':msg,'summary':'s',**k})
def pair(a_mode='default',b_mode='default',user=None,b_args=(),a_args=()):
    fresh(user); start('A','alpha',a_mode,a_args); start('B','beta',b_mode,b_args); time.sleep(8)
def go(calls,wait=7): Q['A']=list(calls); say('A','go'); time.sleep(wait)
import socket
def got(m): return any(m in t for _,t in peer('B'))
def note(): 
    n=[t for _,t in peer('A') if 'delivery notice' in t.lower()]; return n[-1][:420] if n else None
def sc(tag,n=8): return [l for l in screen(tag,30) if any(k in l.lower() for k in ('message','held','hold','refus','crosssession','dropped','expired','idle','allow','approve'))][-n:]
def wset(path,obj): os.makedirs(os.path.dirname(path),exist_ok=True); json.dump(obj,open(path,'w'))
def layer(title,user=None,project=None,local=None,b_mode='default',flag=None):
    fresh(user)
    if project is not None: wset('/tmp/c/wb/.claude/settings.json',project)
    if local is not None: wset('/tmp/c/wb/.claude/settings.local.json',local)
    start('A','alpha'); start('B','beta',b_mode,['--settings',json.dumps(flag)] if flag else []); time.sleep(8)
    scr=sc('B',3)
    go([('ListAgents',{})],4); ls=results('A')[-1].split('Peer sessions')[-1][:200]
    go([send('beta','MSG1 layer')],8)
    print(f'### {title}: B收到={got("MSG1")}\n  清單 {ls!r}\n  A結果 {results("A")[-1][:420]}\n  B啟動畫面 {scr}\n  B畫面 {sc("B")}\n  通知 {note()}')
I=lambda v:{'crossSessionInbound':v}
layer('user=hold',I('hold'))
layer('user=refuse',I('refuse'))
layer('user=accept B=bypass',I('accept'),b_mode='bypassPermissions')
layer('project=accept B=bypass（放寬）',project=I('accept'),b_mode='bypassPermissions')
layer('local=accept B=bypass（放寬）',local=I('accept'),b_mode='bypassPermissions')
layer('user=accept project=refuse',I('accept'),project=I('refuse'))
layer('user=hold project=accept',I('hold'),project=I('accept'))
layer('user=refuse --settings=accept',I('refuse'),flag=I('accept'))
layer('user=accept project=無效值',I('accept'),project=I('ask'))
layer('receiver deny SendMessage',{'permissions':{'deny':['SendMessage','ListAgents']}})
print('=== notify_when_idle')
pair(); go([('SendMessage',{'to':'beta','notify_when_idle':True})],8); print('A',results('A')[-1][:400]); print('B畫面',sc('B')); print('A畫面',sc('A')); print('A收到',[t[:500] for _,t in peer('A') if 'idle' in t.lower()][-1:])
n=len(R.get('A',[])); say('B','again'); time.sleep(8); print('B 再次 idle 後 A 新增請求',len(R.get('A',[]))-n)
print('=== 大小與連發')
pair(); go([send('beta','MSG'+'x'*1100000)],10); print('超大',results('A')[-1][:400])
go([send('beta',f'MSG-b{i}') for i in range(60)],45); r=results('A'); bad=[(i,x[:400]) for i,x in enumerate(r) if 'success\\": true' not in x and '"success\\":true' not in x]; print('連發 60：成功',len(r)-len(bad),'首個失敗',bad[:1])
pair(); go([send('beta','MSG-same') for i in range(4)],14); print('相同內容 4 次 A',[x[:200] for x in results('A')][-2:]); print('B 實收次數',max(json.dumps(m).count('MSG-same') for m in R['B']) if R.get('B') else 0)
tm('kill-server'); os._exit(0)
