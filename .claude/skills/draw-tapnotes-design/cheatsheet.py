"""Draws the frames of the page "Cheatsheet" of docs/design/desktop.figcraft as SVG.

python cheatsheet.py <folder> [ids of the frames there are now]

Writes one file for each frame to the folder and prints the commands for `batch` of FigCraft that delete the
old frames and import the new ones in their places. Text and places are those of the app at 480 x 760.
"""
import json
import os
import sys

out = os.path.abspath(sys.argv[1])
os.makedirs(out, exist_ok=True)
INK,MUTED,LIGHT,DIS,BORDER,CANVAS,ACC,TINT,WARN,RED='#1A1A1A','#5D5B54','#787671','#A4A097','#E5E3DF','#F6F5F4','#5645D4','#E6E0F5','#793400','#E03131'
LM,LMT='#793400','#FFE8D4'
TREBLE="M-3,5C-13,-1 -4,-14 6,-8C17,-1 10,12 -1,11C-12,10 -18,-2 -10,-14C-5,-22 11,-32 6,-44C-1,-39 -2,-30 0,-20L7,15C10,31 -10,28 -8,18C-7,12 1,14 0,19C-0.5,22 -3,23 -5,22C-1,27 7.5,25 5.5,15L-1.5,-20C-4,-32 -5,-44 5,-51C16,-37 6,-23 -3,-15C-17,-3 -10,9 -1,9.5C10,10 12,-4 2,-4.5C-3,-5 -7,0 -2.5,4.2Z"
BASS="M-12,23C6,14 6,-9 -3,-9C-7,-9 -10,-6 -10.5,-3C-5,-7 0,1 -6,4C-15,7 -15,-10.5 -3,-10.5C14,-10.5 13,14 -11.5,24Z"
SHARP="M-2.1,-7H-1.2V8.3H-2.1ZM1.2,-8.3H2.1V7H1.2ZM-3.6,-2.5L3.6,-4.8V-2.4L-3.6,-0.1ZM-3.6,2.4L3.6,0.1V2.5L-3.6,4.8Z"
FLAT="M-2.9,-13.2H-1.9V-1.5C0,-3.8 3.5,-3.2 2.9,-0.3C2.4,2 -0.6,3.8 -2.9,5ZM-1.9,-0.3V2.9C0,1.8 1.2,0.6 1.2,-0.9C1.2,-2.3 -0.9,-2.1 -1.9,-0.3Z"
WHOLE="M-8.5,0a8.5,%s 0 1,0 17,0a8.5,%s 0 1,0 -17,0ZM-4,-1C-3,4.1 5,6.2 4,1C3,-4.1 -5,-6.2 -4,-1Z"
N=['Đô','Rê','Mi','Fa','Sol','La','Si']
SEMI=[0,2,4,5,7,9,11]
ABC='CDEFGAB'
def sym(m,name):
    s_=name[-1] if name[-1] in '♭♯' else ''
    return ABC[N.index(name.rstrip('♭♯'))]+s_+str(m//12)
class W:
    def __init__(s,name,h=760,wd=480): s.dy=0; s.o=[]; s.name=name; s.h=h; s.wd=wd
    def r(s,x,y,w,h,fill='none',stroke=None,rx=0,sw=1,id=None):
        y+=s.dy
        s.o.append(f"<rect {f'id=\"{id}\" ' if id else ''}x='{x}' y='{y}' width='{w}' height='{h}' rx='{rx}' fill='{fill}'"+(f" stroke='{stroke}' stroke-width='{sw}'" if stroke else '')+"/>")
    def t(s,x,y,txt,size=14,fill=INK,wt=400,a='start'):
        y+=s.dy
        s.o.append(f"<text x='{x}' y='{y}' font-family='Segoe UI' font-size='{size}' font-weight='{wt}' fill='{fill}' text-anchor='{a}'>{txt}</text>")
    def p(s,d,x,y,k=1,fill=INK,id=None,extra=''):
        y=round(y+s.dy,2)
        s.o.append(f"<path {f'id=\"{id}\" ' if id else ''}d='{d}' transform='translate({x},{y}) scale({k})' fill='{fill}' {extra}/>")
    def l(s,x1,y1,x2,y2,c=INK,w=1): y1=round(y1+s.dy,2); y2=round(y2+s.dy,2); s.o.append(f"<path d='M{x1},{y1}L{x2},{y2}' stroke='{c}' stroke-width='{w}' fill='none'/>")
    def c(s,x,y,r,fill): y+=s.dy; s.o.append(f"<circle cx='{x}' cy='{y}' r='{r}' fill='{fill}'/>")
    def g(s,id): s.o.append(f"<g id='{id}'>")
    def e(s): s.o.append('</g>')
    def save(s):
        open(os.path.join(out,s.name+'.svg'),'w',encoding='utf-8').write(f"<svg xmlns='http://www.w3.org/2000/svg' width='{s.wd}' height='{s.h}' viewBox='0 0 {s.wd} {s.h}'>"+'\n'.join(s.o)+'</svg>')
    def seg(s,x,y,w,h,items,on,off=(),size=14,id='Chọn',gap=6):
        s.g(id); k=(w-gap*(len(items)-1))/len(items)
        for i,it in enumerate(items):
            X=round(x+i*(k+gap),2); sel=i==on; d=i in off
            s.r(X,y,round(k,2),h,TINT if sel else ('#FFFFFF' if d else CANVAS),ACC if sel else (BORDER if d else None),7,1)
            s.t(round(X+k/2,2),y+h/2+size*.36,it,size,ACC if sel else DIS if d else INK,600 if sel else 400,'middle')
        s.e()
    def window(s,tab,pin=True):
        s.r(0.5,0.5,479,s.h-1,'#FFFFFF',BORDER,8,1,'Cửa sổ')
        s.g('Tab')
        for i,(n,w,x) in enumerate(zip(['Nốt','Quãng','Gam','Giọng','Hợp âm','Guitar'],[31,49,37,45,57,47],[20,60,118,165,219,286])):
            sel=i==tab
            s.t(x+w/2,38,n,14,INK if sel else MUTED,600 if sel else 400,'middle')
            if sel: s.r(x,51,w,2,INK)
        s.l(0.5,53.5,479.5,53.5,BORDER); s.e()
        s.g('Menu'); [s.l(366.5,y,379.5,y,MUTED,1.4) for y in(26,31,36)]; s.e()
        s.g('Ghim'); s.r(392,12,36,38,TINT if pin else '#FFFFFF',None if pin else BORDER,8)
        s.p('M-4,-8H4V-6.5L2.8,-5.5V-1L5.5,2V3.5H0.7V9H-0.7V3.5H-5.5V2L-2.8,-1V-5.5L-4,-6.5Z',410,31,1,ACC if pin else MUTED); s.e()
        s.g('Ẩn'); s.l(442,26,452,36,MUTED,1.4); s.l(452,26,442,36,MUTED,1.4); s.e()
        s.dy=-28
    def tips(s,y,open_=False,lines=()):
        s.g('Mẹo nhớ'); s.l(0.5,y+.5,479.5,y+.5,BORDER)
        s.p('M-4,-2.5L0,2.5L4,-2.5' if open_ else 'M-2.5,-4L2.5,0L-2.5,4',22,y+22,1,'none',None,f"stroke='{MUTED}' stroke-width='1.6'")
        s.t(34,y+27,'Mẹo nhớ',14,INK,600)
        for i,(b,t) in enumerate(lines):
            s.t(16,y+52+i*21,b,12.5,INK,600); s.t(104,y+52+i*21,t,12.5,INK)
        s.e()
    def staff(s,x,w,bottom,bass=False,k=.9):
        for o in range(0,10,2): s.l(x,round(bottom-o*5*k,2),x+w,round(bottom-o*5*k,2),LIGHT,.8)
        if bass:
            s.p(BASS,x+20*k,bottom-30*k,k,INK,'Khoá Fa'); [s.c(x+33*k,bottom-30*k+d*k,1.9*k,INK) for d in(-5,5)]
        else: s.p(TREBLE,x+20*k,bottom-10*k,k,INK,'Khoá Sol')
    def note(s,x,bottom,off,k=.9,fill=INK,sign=None,r=5.2,dx=15,ledger=True):
        y=round(bottom-off*5*k,2)
        if ledger:
            for o in list(range(-2,off-1,-2))+list(range(10,off+1,2)): s.l(x-13*k,round(bottom-o*5*k,2),x+13*k,round(bottom-o*5*k,2),INK,.8)
        if sign: s.p(SHARP if sign=='♯' else FLAT,x-dx*k,y,k,fill)
        s.p(WHOLE%(r,r),x,y,k,fill,'Nốt tròn')
        return y
    def whole(s,x,y,w,first,n,marks):
        s.g('Đàn 88 phím'); k=w/52; on={(d//7)*12+SEMI[d%7]+a for d,a in marks}
        l=round(x+(first-5)*k,2); R=round(l+n*k,2); Y=y+s.dy
        s.o.append(f"<path d='M{l},{Y+23}H{R}L{x+w},{Y+38}H{x}Z' fill='{TINT}'/>")
        for i in range(52): s.r(round(x+i*k,2),y,round(k,2),23,LMT if i==23 else '#FFFFFF',INK,1.5,.9)
        for i in range(52):
            d=5+i; m=(d//7)*12+SEMI[d%7]
            if m in on: s.r(round(x+(i+.06)*k,2),y+15,round(k*.88,2),7.4,ACC,None,3.5)
            if d%7 in(2,6) or i==51: continue
            s.r(round(x+(i+.7)*k,2),y,round(k*.6,2),14.3,ACC if m+1 in on else INK,INK,1,.6)
        s.t(round(x+23.5*k,2),y+34,'C4',11.5,LM,600,'middle'); s.e()
    def keys(s,x,y,w,first,n,marks,hw=72,hb=44,labels=True,size=12,lab={},hot=None):
        """first: diatonic of the first white key; marks: {(d,alter): name}"""
        s.whole(x,y,w,first,n,marks); s.dy+=39
        s.g('Phím đàn'); k=w/n; mm={}
        for (d,a),name in marks.items(): mm[(d//7)*12+SEMI[d%7]+a]=name
        dots=[]
        for i in range(n):
            d=first+i; m=(d//7)*12+SEMI[d%7]; on=m in mm
            s.r(round(x+i*k,2),y,round(k,2),hw,TINT if on else LMT if d in lab else '#FFFFFF',INK,2,.9)
            if on: dots.append((x+(i+.5)*k,y+hw-9,ACC,m))
        for i in range(n):
            d=first+i
            if d%7 in(2,6) or i==n-1: continue
            m=(d//7)*12+SEMI[d%7]+1; on=m in mm; bw=k*.6
            s.r(round(x+(i+1)*k-bw/2,2),y,round(bw,2),hb,'#D6B6F6' if on else INK,INK,2,.9)
            if on: dots.append((x+(i+1)*k,y+hb-8,ACC,m))
        for X,Y,c,m in dots:
            s.c(round(X,2),Y,min(3.6,k*.24),c)
            if labels: s.t(round(X,2),y+hw+size+4,mm[m],size,ACC if lab or mm[m]==hot else INK,600,'middle'); s.t(round(X,2),y+hw+2*size+6,sym(m,mm[m]),12,MUTED,400,'middle')
        for d,c in lab.items(): s.t(round(x+(d-first+.5)*k,2),y+hw+size+3,N[d%7],size,c,600,'middle'); s.t(round(x+(d-first+.5)*k,2),y+hw+2*size+6,ABC[d%7]+str(d//7),12,MUTED,400,'middle')
        s.e(); return sorted(dots,key=lambda q:q[3])
    def play(s,x,y):
        s.g('Nghe'); s.r(x,y,120,40,ACC,None,8); s.p('M-4,-6L6,0L-4,6Z',x+41,y+20,1,'#FFFFFF'); s.t(x+53,y+25,'Nghe',14,'#FFFFFF',600); s.e()
    def lbl(s,y,t): s.t(16,y,t,12,MUTED)
    def root(s,label,on,sign,off=()):
        s.lbl(104,label); s.seg(16,110,304,38,N,on,(),15,'Nốt'); s.seg(334,110,130,38,['♭','♮','♯'],sign,off,16,'Dấu')
    def clef(s,y): s.seg(24,y,190,34,['Khoá Sol','Khoá Fa'],0,(),13,'Khoá')

def notes_tab(name,all_):
    w=W(name); w.window(0)
    w.t(16,112,'Nốt cam là nốt mốc. Rê hoặc bấm nốt khác để tra.',12,MUTED)
    w.g('Hiện hết tên'); w.t(418,112,'Hiện hết tên',12,INK,400,'end')
    w.r(424,96,40,22,ACC if all_ else '#FFFFFF',None if all_ else LIGHT,11); w.c(453 if all_ else 435,107,7.5,'#FFFFFF' if all_ else LIGHT); w.e()
    for y,bass,first,base,marks in((131,False,28,30,(28,32,35)),(280,True,16,18,(21,24,28))):
        w.g('Khuông Fa' if bass else 'Khuông Sol'); w.r(16.5,y+.5,447,140,'#FFFFFF',BORDER,12); b=y+77
        sel=lambda d: d==33 and not bass
        for i in range(13):
            if sel(first+i): w.r(83+i*28.6,y+10,26,122,TINT,None,5,1,'Nốt đang tra')
        w.staff(28,424,b,bass,1)
        for i in range(13):
            d=first+i; X=round(96+i*28.6,2); lm=d in marks; c=LM if lm else ACC if sel(d) else None
            w.note(X,b,d-base,1,c or INK)
            if lm: w.r(X-13,y+99,26,33,LMT,None,5)
            if c or all_: w.t(X,y+113,N[d%7],14,c or MUTED,600 if c else 400,'middle'); w.t(X,y+128,ABC[d%7]+str(d//7),12,MUTED,400,'middle')
        w.e()
    w.g('Kết quả'); w.r(16,428,448,50,TINT,None,12)
    w.t(32,461,'La',22,ACC,600); w.t(64,460,'A4',16,ACC); w.t(98,451,'Trên Sol một bậc',14,INK,600); w.t(98,468,'Khe 2, khoá Sol',12,MUTED); w.e()
    w.keys(16,487,448,16,25,{(33,0):'La'},85,53,True,12,{21:LM,24:LM,28:LM,32:LM,35:LM})
    w.t(16,630,'♯ là phím sát bên phải, ♭ là phím sát bên trái, tính cả phím đen.',12,MUTED); w.tips(644); w.save()
notes_tab('1-not',False); notes_tab('2-not-hien-het-ten',True)

w=W('3-quang'); w.window(1); w.root('Nốt dưới',2,0,(2,)); w.lbl(169,'Quãng')
Q=['1 đúng','2 thứ','2 trưởng','3 thứ','3 trưởng','4 đúng','4 tăng','5 giảm','5 đúng','6 thứ','6 trưởng','7 thứ','7 trưởng','8 đúng']
w.seg(16,178,448,38,Q[:7],4,(),13,'Quãng 1 đến 4'); w.seg(16,222,448,38,Q[7:],-1,(0,),13,'Quãng 5 đến 8')
w.g('Kết quả'); w.r(16.5,268.5,447,193,'#FFFFFF',BORDER,12); w.clef(279); w.staff(28,200,394,False,1.05)
for X,o,sg,n,y in((117,0,'♭','Mi♭','E♭4'),(185,2,None,'Sol','G4')): w.note(X,394,o,1.05,INK,sg); w.t(X,433,n,14,INK,600,'middle'); w.t(X,448,y,12,MUTED,400,'middle')
w.t(248,309,'Mi♭ lên Sol',20,INK,600); w.t(248,333,'Quãng 3 trưởng',14,INK); w.t(248,356,'4 nửa cung',14,MUTED); w.play(248,368); w.e()
w.keys(16,470,448,28,14,{(30,-1):'Mi♭',(32,0):'Sol'},115,71,True,14); w.tips(634); w.save()

w=W('4-gam'); w.window(2); w.root('Nốt chủ',5,1,(0,2))
w.lbl(169,'Loại gam'); w.seg(16,175,448,38,['Trưởng','Thứ tự nhiên','Thứ hoà thanh'],2,(),15,'Loại gam')
w.g('Kết quả'); w.t(16,243,'La thứ hoà thanh (Am)',20,INK,600); w.play(344,221)
w.r(16.5,268.5,447,222,'#FFFFFF',BORDER,12); w.clef(280); w.staff(28,424,402,False,1.15)
names=['La','Si','Đô','Rê','Mi','Fa','Sol♯','La']
for i,n in enumerate(names):
    X=129+i*43.5; c=ACC if i==6 else INK; w.note(X,402,3+i,1.15,c,'♯' if i==6 else None)
    w.t(X,444,n,15,c,600,'middle'); w.t(X,460,['A4','B4','C5','D5','E5','F5','G♯5','A5'][i],13,MUTED,400,'middle'); w.t(X,479,['I','II','III','IV','V','VI','VII','I'][i],13,MUTED,400,'middle')
w.e()
d=w.keys(16,499,448,28,14,{(33+i,1 if i==6 else 0):n for i,n in enumerate(names)},115,71,False)
for a,b,t in zip(d,d[1:],['1','½','1','1','½','1½','½']): w.t(round((a[0]+b[0])/2,2),631,t,14,ACC if t=='1½' else INK,600,'middle')
w.t(16,657,'Số dưới phím: khoảng cách tính bằng cung.',12,MUTED); w.t(16,675,'Bậc VII nâng nửa cung: Sol thành Sol♯.',12,MUTED); w.tips(689); w.save()

w=W('5-giong'); w.window(3); w.lbl(104,'Hoá biểu')
w.seg(16,110,448,38,['4♭','3♭','2♭','1♭','0','1♯','2♯','3♯','4♯'],2,(),15,'Hoá biểu')
w.g('Khuông'); w.r(16.5,156.5,447,165,'#FFFFFF',BORDER,12); w.clef(167); w.staff(28,200,284,False,1.08)
for i,p in enumerate((4,7)): w.p(FLAT,72+i*9,round(284-p*5.4,2),1.08,INK)
w.t(248,218,'Hai dấu giáng',16,INK,600); w.t(248,241,'Si♭, Mi♭',14,MUTED); w.e()
for x,t,s_,ch in((16,'Si♭ trưởng','B♭',[('I','Si♭ trưởng','B♭'),('IV','Mi♭ trưởng','E♭'),('V','Fa trưởng','F')]),(244,'Sol thứ','Gm',[('I','Sol thứ','Gm'),('IV','Đô thứ','Cm'),('V','Rê trưởng','D')])):
    w.g(t); w.r(x+.5,330.5,219,193,'#FFFFFF',BORDER,12); w.t(x+13,358,t,17,INK,600); w.t(x+207,357,s_,14,MUTED,400,'end')
    for i,(a,b,c) in enumerate(ch):
        Y=368+i*43; w.r(x+8,Y,204,38,CANVAS,None,8); w.t(x+17,Y+23,a,12,MUTED); w.t(x+41,Y+24,b,14,INK); w.t(x+203,Y+24,c,14,ACC,600,'end')
    w.t(x+9,512,'Bậc VII nâng: Fa♯' if x>99 else 'Song song: Sol thứ',12,MUTED); w.e()
w.t(16,545,'Bấm một hợp âm để mở nó ở tab Hợp âm.',12,MUTED)
w.tips(560,True,[('Có ♯','từ dấu cuối lên nửa cung là giọng trưởng'),('Từ hai ♭','dấu áp chót là giọng trưởng'),('Giọng thứ','từ giọng trưởng xuống một cung rưỡi'),('Thứ tự ♯','Fa Đô Sol Rê'),('Thứ tự ♭','Si Mi La Rê')]); w.save()

w=W('6-hop-am'); w.window(4); w.root('Nốt gốc',5,1)
w.lbl(169,'Loại hợp âm'); w.seg(16,175,448,38,['Trưởng','Thứ','Giảm','Tăng','Bảy'],1,(),15,'Loại hợp âm')
w.lbl(234,'Thể'); w.seg(16,240,448,38,['Thể gốc','Đảo 1','Đảo 2'],1,(),15,'Thể')
w.g('Kết quả'); w.r(16.5,286.5,447,165,'#FFFFFF',BORDER,12); w.clef(297); w.staff(28,158,413,False,1.07)
for i,(o,n) in enumerate(((-2,'Đô'),(0,'Mi'),(3,'La'))):
    c=ACC if o==3 else INK; w.note(127,413,o,1.07,c,None,4.9); w.t(211,431-i*16,n,14,c,600,'middle')
w.t(248,327,'La thứ (Am)',20,INK,600); w.t(248,351,'Đảo 1, Đô thấp nhất',14,INK); w.t(248,374,'4 + 5 nửa cung',14,MUTED); w.play(248,386); w.e()
w.keys(16,461,448,28,14,{(28,0):'Đô',(30,0):'Mi',(33,0):'La'},115,71,True,14,{},'La')
w.t(16,634,'Tím là nốt gốc.',12,MUTED); w.tips(648); w.save()

def fret(w,x,y,r,txt,on,open_=False):
    w.o.append(f"<circle cx='{x}' cy='{round(y+w.dy,2)}' r='{r}' fill='{TINT if on and not open_ else '#FFFFFF'}' stroke='{ACC if on else INK}' stroke-width='1.3'/>")
    if txt: w.t(x,round(y+3.5,2),txt,10,INK,600,'middle')
def guitar(name,kind,on,sign=1):
    w=W(name); w.window(5); w.root('Nốt, hoặc nốt gốc',on,sign)
    w.lbl(169,'Tra gì'); w.seg(16,175,448,38,['Một nốt','Trưởng','Thứ','Giảm','Tăng','Bảy'],kind,(),15,'Tra gì')
    return w
w=guitar('9-guitar-not',0,2)
w.lbl(234,'Quãng tám'); w.seg(16,240,448,38,['E3','E4','E5','E6'],2,(),15,'Quãng tám')
w.t(16,307,'Mi (E5)',20,INK,600); w.play(344,286)
w.g('Nốt trên khuông'); w.r(16.5,334.5,447,180,'#FFFFFF',BORDER,12); w.staff(29,198,453,False,1.35); w.note(153,453,7,1.35,ACC,None)
for i,t in enumerate(['Dây 1 buông','Dây 2, ngăn 5','Dây 3, ngăn 9']): w.t(248,356+i*27,t,14,INK)
w.e()
w.g('Cần đàn')
for i,n in enumerate(['Mi','Si','Sol','Rê','La','Mi']):
    y=541+i*26; w.t(31,y+4,f'{i+1} {n}',11,INK,600,'middle'); w.l(82,y,457,y,LIGHT,round(1+.35*i,2))
for i in range(13): w.l(round(82+i*31.25,2),541,round(82+i*31.25,2),671,INK,5 if i==0 else 1)
for i in range(12): w.t(round(97.6+i*31.25,2),700,i+1,11,INK,600,'middle')
for s_,f in((1,0),(2,5),(3,9)): fret(w,64 if f==0 else round(66.4+f*31.25,2),541+(s_-1)*26,12.5,'Mi',True,f==0)
w.e(); w.t(16,729,'Guitar nghe thấp hơn nốt viết một quãng tám.',12,MUTED); w.tips(742); w.save()

w=guitar('10-guitar-hop-am',1,3)
w.t(16,242,'Fa trưởng (F)',20,INK,600); w.play(344,221); w.t(16,283,'Fa, La, Đô',14,INK)
for i,(t,first,frets,fingers,bar) in enumerate((('Ngăn 1',1,'xx3211','003211',0),('Chặn ngăn 1',1,'133211','134211',(0,5)),('Ngăn 3',3,'xx3565','001243',0),('Chặn ngăn 8',8,'x8ttt8','012341',(1,5)))):
    X,Y=35+i*112,331; w.g('Thế bấm: '+t); w.t(X+36,308,t,13,INK,600,'middle')
    for k in range(6): w.l(round(X+k*14.4,2),Y,round(X+k*14.4,2),Y+76,INK,.8)
    for k in range(5): w.l(X,Y+k*19,X+72,Y+k*19,INK,3 if k==0 and first==1 else .8)
    if first>1: w.t(X+85,Y+13,first,10,INK,600,'middle')
    if bar: w.l(round(X+bar[0]*14.4,2),Y+9.5,round(X+bar[1]*14.4,2),Y+9.5,INK,5.5)
    for k,(f,g) in enumerate(zip(frets,fingers)):
        x=round(X+k*14.4,2)
        if f=='x': w.t(x,Y-5,'×',10,INK,600,'middle'); continue
        f=10 if f=='t' else int(f); root=([4,9,2,7,11,4][k]+f)%12==5
        fret(w,x,Y+(f-first+.5)*19,7,g,root)
    w.e()
w.t(16,434,'Tím là nốt gốc. Số là ngón tay, × là dây không gảy.',12,MUTED); w.tips(448); w.save()

w=W('8-tro-giup'); w.window(-1); w.dy=0
w.g('Trợ giúp'); w.t(16,85,'Trợ giúp',20,INK,600); y=117
for part,lines in (('Phím tắt',[('Ctrl+Alt+N',['hiện hoặc ẩn bảng tra, bấm được từ mọi chương trình.']),('1 đến 6',['mở từng tab, từ trái sang phải.']),('Esc',['đóng trang này, hoặc ẩn bảng tra.'])]),
 ('Cửa sổ',[('Dời',['kéo chỗ trống bất kỳ.']),('Đổi cỡ',['kéo mép hoặc góc cửa sổ.']),('Ghim',['bật thì bảng tra luôn nằm trên cửa sổ khác.']),('Dấu ✕',['chỉ ẩn đi. Muốn tắt hẳn: bấm chuột phải vào biểu tượng ở','khay hệ thống, chọn Thoát.'])]),
 ('Tra cứu',[('Nốt',['rê chuột lên nốt để xem nhanh, bấm để giữ lại.']),('C4',['chữ là tên nốt, số là quãng tám. C4 là Đô giữa.']),('Nút mờ',['không ghép được với các lựa chọn khác, vì sẽ cần dấu hoá kép,','quá bốn dấu ở hoá biểu, hoặc không có trên cần đàn.']),('Giọng',['bấm một hợp âm để mở nó ở tab Hợp âm.']),('Nghe',['phát những nốt đang hiện. Chọn thứ khác thì tiếng dừng.'])])):
    w.t(16,y,part,14,INK,600); y+=26
    for a,b in lines:
        w.t(16,y,a,12.5,INK,600)
        for k in b: w.t(116,y,k,12.5,INK); y+=17
        y+=9
    y+=4
w.r(16,y-10,120,38,CANVAS,None,8); w.t(76,y+14,'Đóng',14,INK,400,'middle'); w.e(); w.save()

w=W('7-thong-bao',450,420)
w.r(0,0,420,450,CANVAS)
w.g('Phím tắt bị chiếm'); w.t(16,24,'Phím tắt bị chương trình khác chiếm',12,MUTED); w.r(16.5,34.5,387,58,LMT,None,10); w.t(32,58,'Ctrl+Alt+N đang được chương trình khác dùng.',14,WARN,600); w.t(32,79,'Mở bảng tra bằng biểu tượng ở khay hệ thống.',12.5,INK); w.e()
w.g('Không có tiếng'); w.t(16,122,'Bấm Nghe khi máy không có thiết bị phát',12,MUTED); w.r(16.5,132.5,387,58,'#FDE0EC',None,10); w.t(32,156,'Máy không phát được tiếng.',14,'#A02E6D',600); w.t(32,177,'Kiểm tra loa hoặc tai nghe rồi bấm Nghe lại.',12.5,INK); w.e()
def menu(x,name,label,items):
    w.g(name); w.t(x,220,label,12,MUTED); w.r(x+.5,230.5,160,10+38*len(items),'#FFFFFF',BORDER,10)
    for i,t in enumerate(items):
        if i==0: w.r(x+6,236,149,38,TINT,None,8)
        w.t(x+18,260+i*38,t,14,ACC if i==0 else INK)
    w.e()
menu(16,'Menu','Menu ở nút ba vạch',['Trợ giúp','Giới thiệu','English'])
menu(220,'Menu khay hệ thống','Menu ở khay hệ thống',['Hiện','Trợ giúp','Giới thiệu','Thoát'])
w.g('Nút ghim'); w.t(16,378,'Ghim: bật và tắt',12,MUTED)
for x,on in((16,1),(64,0)):
    w.r(x+.5,388.5,36,38,TINT if on else '#FFFFFF',None if on else BORDER,7); w.p('M-4,-8H4V-6.5L2.8,-5.5V-1L5.5,2V3.5H0.7V9H-0.7V3.5H-5.5V2L-2.8,-1V-5.5L-4,-6.5Z',x+18.5,407.5,1,ACC if on else MUTED)
w.t(120,412,'Rê chuột: "Luôn nằm trên cùng"',12,MUTED); w.e(); w.save()

# File, name of the frame, and where it is on the page.
FRAMES = [
    ('1-not', '1 · Nốt', 0, 62),
    ('2-not-hien-het-ten', '2 · Nốt, hiện hết tên', 560, 62),
    ('3-quang', '3 · Quãng', 1120, 62),
    ('4-gam', '4 · Gam', 0, 952),
    ('5-giong', '5 · Giọng', 560, 952),
    ('6-hop-am', '6 · Hợp âm', 1120, 952),
    ('7-thong-bao', '7 · Thông báo, menu, ghim', 1680, 62),
    ('8-tro-giup', '8 · Trợ giúp', 1680, 952),
    ('9-guitar-not', '9 · Guitar, một nốt', 2240, 62),
    ('10-guitar-hop-am', '10 · Guitar, hợp âm', 2240, 952),
]
commands = [{'command': 'edit.delete', 'params': {'ids': [int(i) for i in sys.argv[2:]]}}] if sys.argv[2:] else []
for file, name, x, y in FRAMES:
    path = os.path.join(out, file + '.svg')
    commands.append({'command': 'file.import', 'as': file, 'params': {'path': path, 'x': x, 'y': y}})
    commands.append({'command': 'node.set', 'params': {'ids': [{'$ref': file}], 'name': name}})
print(json.dumps(commands))
