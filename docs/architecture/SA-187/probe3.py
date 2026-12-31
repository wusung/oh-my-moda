"""SA-187：Claude Code 的 AskUserQuestion 對照；假 Messages API 在 loopback。probe.py <claude> <情境>"""
import codecs,fcntl,json,os,pty,select,struct,subprocess,sys,termios,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
import pyte
exe,sc=sys.argv[1],sys.argv[2]
O=lambda *n:[{'label':x,'description':'說明'+x} for x in n]
Q1={'question':'要用哪個資料庫？','header':'資料庫','options':O('Postgres','SQLite','MySQL'),'multiSelect':False}
Q2={'question':'要開哪些功能？','header':'功能','options':O('登入','匯出','搜尋'),'multiSelect':True}
SP='SP'; DN='\x1b[B'; UP='\x1b[A'; EN='\r'; ES='\x1b'; TB='\t'; RT='\x1b[C'; LT='\x1b[D'
S={
 'one':([Q1],['1']), 'enter':([Q1],[DN,EN]), 'multi':([Q2],['1',DN,DN,' ',DN,DN,EN,EN]), 'multienter':([Q2],[EN,DN,EN,RT,EN]),
 'two':([Q1,Q2],['2','1','3',RT,EN]), 'back':([Q1,Q2],['2',LT,'1','2',RT,EN]),
 'other':([Q1],['4','自填 abc',EN]), 'othermulti':([Q2],['1','4','自填',EN,RT,EN]), 'otherempty':([Q1],[DN,DN,DN,EN,EN]),
 'esc':([Q1],[ES]), 'escpart':([Q1,Q2],['2',ES]), 'ctrlc':([Q1],['\x03']), 'chat':([Q1],[DN,DN,DN,DN,EN]),
 'bad1':([dict(Q1,options=O('只有一個'))],[]), 'bad5':([Q1]*5,[]), 'dup':([Q1,Q1],[]), 'print':([Q1],[]),
 'skip':([Q1,Q2],[RT,RT,EN]), 'multinone':([Q2],[UP,EN]), 'skipone':([Q1,Q2],['2',RT,EN]), 'odd':([dict(Q1,question='含"引號"\n第二行\x1b[31m紅？',header='很長很長很長的標題文字',options=[{'label':'a, b','description':'第一行\n第二行'},{'label':'c"d','description':'長'*70}])],['1']), 'edit':([Q1],['4','abc',LT,'X','\x7f','\x7f',UP,DN,EN]), 'digits':([Q1],['4','12',EN]),
 'typed':([Q1],['x','y',EN]), 'cancelreview':([Q1,Q2],['2','1',RT,DN,EN]),
}
qs,keys=S[sc]; log=open(f'/tmp/lead-187/out/{sc}.txt','w'); N=[0]; LAST=threading.Event()
class H(BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def log_message(self,*a): pass
    def do_GET(self): self.send_response(404); self.send_header('content-length','0'); self.end_headers()
    do_HEAD=do_GET
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers.get('content-length',0))) or b'{}')
        if 'messages' not in b or 'count_tokens' in self.path: return self.do_GET()
        main=bool(b.get('tools')); ask=False
        if main:
            N[0]+=1; ask=N[0]==1
            if ask:
                t=[x for x in b['tools'] if x.get('name')=='AskUserQuestion']
                log.write('TOOLS '+' '.join(x.get('name','?') for x in b['tools'])+'\n')
                if sc in('one','print'): json.dump(t,open(f'/tmp/lead-187/out/schema-{sc}.json','w'),ensure_ascii=False,indent=1)
            else:
                log.write(f'REQUEST {N[0]} '+json.dumps(b['messages'][-1],ensure_ascii=False)+'\n'); LAST.set()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('connection','close'); self.end_headers()
        def ev(k,d): self.wfile.write(f'event: {k}\ndata: {json.dumps(dict(type=k,**d))}\n\n'.encode()); self.wfile.flush()
        try:
            ev('message_start',{'message':{'id':'msg_%f'%time.time(),'type':'message','role':'assistant','model':b['model'],'content':[],'stop_reason':None,'usage':{'input_tokens':10,'output_tokens':1}}})
            if ask:
                ev('content_block_start',{'index':0,'content_block':{'type':'tool_use','id':'toolu_1','name':'AskUserQuestion','input':{}}})
                ev('content_block_delta',{'index':0,'delta':{'type':'input_json_delta','partial_json':json.dumps({'questions':qs})}})
            else:
                ev('content_block_start',{'index':0,'content_block':{'type':'text','text':''}})
                ev('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'STUB-END'}})
            ev('content_block_stop',{'index':0})
            ev('message_delta',{'delta':{'stop_reason':'tool_use' if ask else 'end_turn','stop_sequence':None},'usage':{'output_tokens':5}}); ev('message_stop',{})
        except OSError: pass
srv=ThreadingHTTPServer(('127.0.0.1',0),H); threading.Thread(target=srv.serve_forever,daemon=True).start()
h=f'/tmp/lead-187/home-{sc}'; os.makedirs(h+'/w',exist_ok=True); os.makedirs(h+'/.claude',exist_ok=True)
json.dump({'hasCompletedOnboarding':True,'theme':'dark','lastOnboardingVersion':'9.9.9','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{h+'/w':{'hasTrustDialogAccepted':True,'hasCompletedProjectOnboarding':True}}},open(h+'/.claude/.claude.json','w'))
env={'HOME':h,'PATH':'/usr/bin:/bin','TERM':'xterm-256color','LANG':'C.UTF-8','CLAUDE_CONFIG_DIR':h+'/.claude','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','ANTHROPIC_MODEL':'claude-sonnet-4-5','CLAUDE_CODE_MAX_RETRIES':'0'}
if sc=='print':
    r=subprocess.run([exe,'-p','go'],cwd=h+'/w',env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=40)
    log.write(f'EXIT {r.returncode}\nOUT {r.stdout}\nERR {r.stderr}\n'); log.close(); os._exit(0)
a,b=pty.openpty(); fcntl.ioctl(b,termios.TIOCSWINSZ,struct.pack('HHHH',50,100,0,0))
p=subprocess.Popen([exe],cwd=h+'/w',env=env,stdin=b,stdout=b,stderr=b,start_new_session=True); os.close(b)
sn=pyte.Screen(100,50); st=pyte.Stream(sn); dec=codecs.getincrementaldecoder('utf8')('replace')
def pump(sec,quiet):
    end=time.time()+sec; last=time.time()
    while time.time()<end:
        if select.select([a],[],[],0.1)[0]:
            try: d=os.read(a,65536)
            except OSError: return
            st.feed(dec.decode(d)); last=time.time()
            if b'\x1b[c' in d: os.write(a,b'\x1b[?62c')
        if time.time()-last>quiet: return
def shot(n): log.write(f'--- {n}\n'+'\n'.join(l.rstrip() for l in sn.display if l.strip())+'\n'); log.flush()
pump(15,2); os.write(a,b'go'); pump(3,0.4); os.write(a,b'\r'); pump(10,1.5); shot('題目')
for k in keys: os.write(a,k.encode()); pump(4,0.7); shot(f'按 {k!r}')
LAST.wait(3); pump(3,1); shot('最後'); p.kill(); os._exit(0)
