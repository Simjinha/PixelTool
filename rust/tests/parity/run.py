import json,subprocess,re,sys
def snake(k): return re.sub(r'([A-Z])',lambda m:'_'+m.group(1).lower(),k)
cases=[
 ('char',353,435,64,{'outline':'outer'}),('char',353,435,64,{'outline':'outer','olW':'2','olCorner':'8','olTone':'shade','olJag':True}),('rabbit',736,736,64,{'outline':'inner','olTone':'shade','olHue':'warm','olDark':2,'olSat':90}),('char',353,435,32,{'outline':'outer','olAuto':False,'olColor':'#203040'}),
 ('char',353,435,64,{}),('char',353,435,32,{}),('rabbit',736,736,128,{}),('rabbit',736,736,64,{}),('rabbit',736,736,32,{}),
 ('char',353,435,64,{'method':'mode'}),('char',353,435,64,{'method':'avg','pal':'pico'}),('char',353,435,64,{'method':'center','pal':'mono'}),
 ('char',353,435,64,{'merge':8,'darkBoost':60,'edgeCol':True,'spike':True,'olThin':True}),('char',353,435,64,{'darkUni':True,'k':5,'sat':-20,'con':30,'bri':10}),
 ('dot',140,144,128,{'raw':True}),('dot',140,144,64,{'raw':True}),('dot',140,144,160,{'raw':True,'rawClean':True}),
 ('char',353,435,64,{'bgMode':'all','tol':60,'pad':3,'align':'center','thr':70}),
]
for name,w,h,n,st in cases:
    js=json.dumps(st)
    subprocess.run(['node','/tmp/h/harness.js',f'/tmp/t/{name}.rgba',str(w),str(h),str(n),'/tmp/h/j.rgba',js],check=True)
    rs={snake(k):(int(v) if k in('olW','olCorner') else v) for k,v in st.items()}
    json.dump(rs,open('/tmp/h/s.json','w'))
    ext='jpg' if name=='rabbit' else 'png'
    subprocess.run(['/home/user/pixeltool/rust/target/debug/dot-gongbang','--convert',f'/tmp/t/{name}.{ext}',str(n),str(n),'/tmp/h/r.png','/tmp/h/s.json'],check=True,capture_output=True)
    out=subprocess.run(['python3','/tmp/h/cmp.py','/tmp/h/j.rgba','/tmp/h/r.png',str(n)],capture_output=True,text=True).stdout
    print(name,n,st,'=>',out.splitlines()[0], '|', [l for l in out.splitlines() if l.startswith('big')])
