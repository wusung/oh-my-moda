"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; T=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); T.append(b)
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def screen(): return [l.strip()[:150] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'}]
FLAGS=None
def start():
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w')
    open('/tmp/c/ed.sh','w').write('#!/bin/sh\ncp "$1" /tmp/c/editor-saw\nprintf " EDITED" >>"$1"\n'); os.chmod('/tmp/c/ed.sh',0o755)
    open('/tmp/c/hk.py','w').write("import sys,json;open('/tmp/c/hook','a').write(json.dumps(json.load(sys.stdin)['prompt'])+'\\n')")
    json.dump({'hooks':{'UserPromptSubmit':[{'hooks':[{'type':'command','command':'/usr/bin/python3 -I /tmp/c/hk.py'}]}]}},open('/tmp/c/h/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}},**({'cachedGrowthBookFeatures':FLAGS} if FLAGS else {})},open('/tmp/c/h/.claude.json','w'))
    os.makedirs('/tmp/c/w/.claude/commands'); open('/tmp/c/w/.claude/commands/echo.md','w').write('CUSTOMCMD=[$ARGUMENTS]\n')
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','EDITOR':'/tmp/c/ed.sh','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    R.clear(); T.clear(); Q.clear(); tm('kill-server')
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe])+'; sleep 60')
    time.sleep(5); ENV.clear(); ENV.update(env)
def typ(s): tm('send-keys','-l',s); time.sleep(0.8)
def paste(s): subprocess.run(['tmux','-S','/tmp/tm','load-buffer','-'],input=s,text=True); tm('paste-buffer','-p','-r','-d'); time.sleep(1.5)
def key(k,w=1.2): tm('send-keys',k); time.sleep(w)
def sent(label):
    print('## '+label,flush=True)
    print('   輸入列',[l for l in screen() if l.startswith('❯') or 'Pasted' in l][-3:])
    key('Enter',5)
    if not R: print('   未送出',screen()[-6:]); return
    for x in R[-1]:
        if x['role']!='user': continue
        for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
            t=c.get('text','')
            if c.get('type')=='text' and not t.startswith('<system-reminder>'): print('   送出',json.dumps(t,ensure_ascii=False)[:1500])
    if os.path.exists('/tmp/c/hook'): print('   hook prompt',open('/tmp/c/hook').read().strip()[-500:])
def sysnote():
    s=json.dumps(T[0]['system'],ensure_ascii=False)+json.dumps(T[0]['messages'],ensure_ascii=False); i=s.find('pasted_content')
    print('   系統提示含 pasted_content:',s[max(0,i-200):i+700] if i>=0 else '無')
TEN='\n'.join(f'L{i}' for i in range(10))
def users():
    out=[]
    for x in (R[-1] if R else []):
        if x['role']!='user': continue
        for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
            if c.get('type')=='text' and not c['text'].startswith('<system-reminder>'): out.append(c['text'][:260])
    return out
def resume(label,pre,body,post=''):
    start()
    if pre: typ(pre)
    paste(body)
    if post: typ(post)
    key('Enter',5); sent=users()
    print('##',label,'reqs',len(R),'送出',json.dumps(sent,ensure_ascii=False)[:600])
    import glob
    for f in glob.glob('/tmp/c/h/.claude/projects/*/*.jsonl'):
        sid=os.path.basename(f)[:-6]
        for l in open(f):
            j=json.loads(l)
            if j.get('type')=='user' and not j.get('isMeta'): print('   存檔 user',json.dumps(j['message']['content'],ensure_ascii=False)[:420], {k:(str(v)[:200]) for k,v in j.items() if 'aste' in k})
            elif 'aste' in l and j.get('type') not in ('attachment',): print('   存檔其他',j.get('type'),l[:300])
    h='/tmp/c/h/.claude/history.jsonl'
    if os.path.exists(h): print('   history.jsonl',open(h).read()[:500])
    tm('kill-server'); R.clear()
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in ENV.items()]+[exe,'--resume',sid])+'; sleep 60')
    time.sleep(6); print('   resume 畫面',screen()[3:][-22:])
    key('Up',2); print('   按 Up 輸入列',[l for l in screen() if l.startswith('❯')][-2:]); key('Escape'); key('Escape')
    tm('send-keys','C-u'); time.sleep(1); typ('next'); key('Enter',5); print('   resume 後請求中的舊訊息',json.dumps(users()[:2],ensure_ascii=False)[:420],flush=True)
ENV={}
resume('折疊貼上',' ' if False else 'see ',TEN)
resume('只有貼上','',TEN)
def cmd(label,pre,body,post=''):
    start()
    if pre: typ(pre)
    paste(body)
    if post: typ(post)
    line=[l for l in screen() if l.startswith('❯') or l.startswith('!')][-2:]; key('Enter',6)
    print('##',label,'輸入列',line,'ran=',os.path.exists('/tmp/c/w/ran'),'\n   送出',json.dumps(users(),ensure_ascii=False)[:500],'\n   畫面',screen()[3:][-8:],flush=True)
F='\nf1\nf2\nf3\nf4'
cmd('貼上以 /echo 開頭','','/echo arg'+F)
cmd('貼上以 /help 開頭','','/help'+F)
cmd('貼上以 ! 開頭','','!touch /tmp/c/w/ran'+F)
cmd('先打空格再貼 /echo',' ','/echo arg'+F)
cmd('先打 / 再貼','/','echo arg'+F)
cmd('先打 ! 再貼','!','touch /tmp/c/w/ran'+F)
cmd('短貼上 /echo（對照，不折疊）','','/echo short')
cmd('短貼上 !（對照）','','!touch /tmp/c/w/ran')
start(); paste('/echo arg'+F); key('C-g',4); line=[l for l in screen() if l.startswith('❯')][-2:]; key('Enter',6); print('## 折疊貼上 /echo 經外部編輯器',line,json.dumps(users(),ensure_ascii=False)[:400],flush=True)
tm('kill-server'); os._exit(0)
