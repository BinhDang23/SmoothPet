from pathlib import Path
import sys,subprocess as sp,time,json,statistics,threading
app=Path(sys.argv[1] if len(sys.argv)>1 else 'dist')/'PetCursor.exe'
skins='black orange tuxedo calico siamese white maine_coon dog hamster rabbit goose dog dog dog dog dog dog'.split()
def probe(i,scale=.35,seconds=.22):
 p=sp.Popen([str(app.resolve()),'--smooth-bench'],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.PIPE,text=True,encoding='utf8',errors='replace')
 err=[]
 thread=threading.Thread(target=lambda:err.extend(p.stderr)); thread.start()
 cfg=dict(display=dict(show_cat=True,fps_limit=60,language="en"),skin=dict(preset=skins[i],ball=[4,1,1],groom_seconds=20),cat=dict(scale=scale),room_size=80,volume=0,world=True,adaptive=True,pet_variant=i,toy_variant=i%9)
 p.stdin.write(json.dumps(cfg)+'\n');p.stdin.flush()
 time.sleep(seconds)
 p.stdin.close()
 p.wait(7);thread.join()
 out=p.stdout.read()
 pixels=next((list(map(int,l.split()[1:])) for l in err if l.startswith('pixels ')),None)
 times=[int(l.split()[1]) for l in err if l.startswith('present ')]
 print('variant',i,'size',scale,'opaque count, width, height',pixels,'frames',len(times),flush=True)
 assert p.returncode==0 and 'applied' in out and pixels and pixels[0]>100 and min(pixels[1:])>=12,(out,err[:5])
 if seconds>=3:
  t=times[10:]
  dt=sorted((b-a)/1000 for a,b in zip(t,t[1:]))
  print('performance after warmup %.2f fps, p50 %.2f, p95 %.2f, max %.2f ms'%((len(t)-1)*1000000/(t[-1]-t[0]),statistics.median(dt),dt[int(.95*len(dt))],max(dt)),flush=True)
if __name__=='__main__':
 for i in range(17):probe(i,.35,.4)
 for i in (9,12,14):probe(i,1.,3.7)
