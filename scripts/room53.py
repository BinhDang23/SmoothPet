from pathlib import Path
import time, subprocess as sp, ctypes as c, ctypes.wintypes as w, json,sys
u=c.windll.user32
u.SetThreadDpiAwarenessContext(c.c_void_p(-4))
def info(pid=None):
 a=[]
 @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
 def enum(h,_):
  n=w.DWORD()
  u.GetWindowThreadProcessId(h,c.byref(n))
  if (not pid or n.value==pid) and u.IsWindowVisible(h):
   t=c.create_unicode_buffer(128)
   u.GetClassNameW(h,t,128)
   if t.value not in ('PetCursor.Character','PetCursor.Yarn'):return True
   r=w.RECT()
   u.GetWindowRect(h,c.byref(r))
   a.append((t.value,n.value,h,r.left,r.top,r.right-r.left,r.bottom-r.top))
  return True
 u.EnumWindows(enum,0)
 return a


p=sp.Popen([str((Path(sys.argv[1] if len(sys.argv)>1 else 'dist')/'PetCursor.exe').resolve()),'--smooth-bench'],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.DEVNULL,text=True,encoding='utf8',errors='replace')
def send(line):p.stdin.write(line+'\n');p.stdin.flush()
try:
 for variant,pct in [(11,80),(11,50),(12,100),(13,80),(14,80),(14,100),(15,120),(16,80)]:
  cfg=dict(display=dict(language='en',show_cat=True,fps_limit=30),skin=dict(preset='dog',ball=[4,3,1],groom_seconds=20),cat=dict(scale=1.0),room_size=pct,volume=0,world=True,adaptive=True,pet_variant=variant,toy_variant=5+variant%2)
  send(json.dumps(cfg));time.sleep(.8)
  windows=info(p.pid);print(variant,pct,windows,flush=True)
  assert len(windows)>=1
  if variant in [11,12,13,14,15,16]:
   if (variant,pct) not in [(11,50),(14,100)]:send('room')
   for i in range(50):
    time.sleep(.1)
    win=next((w for w in info(p.pid) if w[0]=='PetCursor.Character'),None)
    if win and abs(win[5]-626*pct/100*u.GetDpiForWindow(win[2])/96)<=2:break
   print('room',variant,win,flush=True)
   assert win and abs(win[5]-626*pct/100*u.GetDpiForWindow(win[2])/96)<=2
finally:
 p.stdin.close();p.wait(8);print(p.stdout.read(),p.returncode);assert p.returncode==0




