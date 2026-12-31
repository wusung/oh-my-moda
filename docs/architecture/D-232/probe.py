"""D-232：CC 的段落換行。bwrap 斷網、stub、假金鑰。用法：probe.py <claude> <版本標籤>"""
import json,os,shlex,subprocess,sys,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe,tag=sys.argv[1],sys.argv[2]
ZH='這是 一段 慢慢輸出 的文字 用來確認 換列位置'; EN='abcd efgh ijklmnop qrstuv wxyzabcd efghijkl'   # 兩者每個詞的顯示寬度相同
ASC=' '.join(['abc','de','fghij','k','lmnopqr','st']*12)
PARAS={f'{k}{n}':' '.join([v]*n) for k,v in (('zh',ZH),('en',EN)) for n in range(1,9)}; PARAS['mix']=ASC
MODE=[None]
class H(BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def log_message(self,*a): pass
    def do_GET(s): s.send_response(404); s.send_header('content-length','0'); s.end_headers()
    def do_POST(s):
        b=json.loads(s.rfile.read(int(s.headers.get('content-length',0))) or b'{}')
        if 'messages' not in b or 'count_tokens' in s.path: return s.do_GET()
        key,how=MODE[0]; text=(PARAS[key] if key!='all' else '\n\n'.join(f'[{k}]\n\n{v}' for k,v in PARAS.items()))+'\n\nENDMARK'
        s.send_response(200); s.send_header('content-type','text/event-stream'); s.send_header('connection','close'); s.end_headers(); s.close_connection=True
        def ev(k,d): s.wfile.write(f'event: {k}\ndata: {json.dumps(dict(type=k,**d))}\n\n'.encode()); s.wfile.flush()
        ev('message_start',{'message':{'id':'msg_%f'%time.time(),'type':'message','role':'assistant','model':b['model'],'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}})
        ev('content_block_start',{'index':0,'content_block':{'type':'text','text':''}})
        step=len(text) if how=='once' else 3
        for i in range(0,len(text),step):
            ev('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':text[i:i+step]}})
            if how=='chunk': time.sleep(0.03)
        ev('content_block_stop',{'index':0}); ev('message_delta',{'delta':{'stop_reason':'end_turn','stop_sequence':None},'usage':{'output_tokens':1}}); ev('message_stop',{})
srv=ThreadingHTTPServer(('127.0.0.1',0),H); threading.Thread(target=srv.serve_forever,daemon=True).start()
OUT={}
def run(cols,key,how):
    h=f'/tmp/p/{cols}-{key}-{how}'; w=h+'/w'; os.makedirs(w)
    json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','ANTHROPIC_MODEL':'claude-sonnet-4-5','CLAUDE_CODE_DISABLE_TERMINAL_TITLE':'1'}
    def tm(*a): return subprocess.run(['tmux','-u','-S',h+'/t.sock','-f','/dev/null',*a],env=env,capture_output=True,text=True).stdout
    MODE[0]=(key,how)
    tm('new-session','-d','-x',str(cols),'-y','1500','-c',w,shlex.join(['env','-i',*[f'{k}={v}' for k,v in env.items()],exe]))
    for _ in range(60):
        time.sleep(0.5)
        if '❯' in tm('capture-pane','-p'): break
    time.sleep(1.5); tm('send-keys','-l','go'); time.sleep(0.5); tm('send-keys','Enter')
    for _ in range(120):
        time.sleep(0.5)
        if 'ENDMARK' in tm('capture-pane','-p','-S','-'): break
    time.sleep(2)
    L=tm('capture-pane','-p','-S','-').split('\n'); tm('kill-server')
    a=next((i for i,l in enumerate(L) if l.startswith('●')),None); z=next((i for i,l in enumerate(L) if 'ENDMARK' in l),None)
    OUT[f'{cols}|{key}|{how}']=None if a is None or z is None else L[a:z]
for cols in (38,39,40,41,42,43,44,60,80,100,120): run(cols,'all','once')
for cols in (40,41): 
    run(cols,'all','chunk')
    for key in ('zh2','zh3','zh6','en6'): run(cols,key,'once'); run(cols,key,'chunk')
json.dump({'paras':PARAS,'screens':OUT},open(f'/tmp/out/{tag}.json','w'),ensure_ascii=False,indent=0); os._exit(0)
