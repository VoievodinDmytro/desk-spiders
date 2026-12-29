# variations of the electronic spider: one skeleton, six ways to draw it
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops
import random
N=1024; G=(70,240,125); L=(190,255,205); D=(22,120,62); BG=(9,14,12)
def font(s): return ImageFont.truetype('C:/Windows/Fonts/consolab.ttf',s)
# right side legs: hip, knee, foot; the left side is the mirror
LEGS=[((570,400),(690,270),(640,95)),((585,440),(770,345),(905,190)),((585,490),(775,500),(925,640)),((570,530),(700,640),(745,900))]
CIRC=[[(565,400),(640,325),(640,110)],[(580,440),(700,440),(790,350),(790,200),(890,200)],[(580,490),(770,490),(900,620),(900,700)],[(565,530),(700,665),(700,905)]]
def both(p): return [p,[(N-x,y) for x,y in p]]
def base(edge=D):
    i=Image.new('RGBA',(N,N),(0,0,0,0)); ImageDraw.Draw(i).rounded_rectangle((8,8,N-8,N-8),190,BG+(255,),edge+(255,),18); return i
def line(d,p,w,c):
    d.line(p,c,w,joint='curve')
    for x,y in p: d.ellipse((x-w/2,y-w/2,x+w/2,y+w/2),c)
def shape(w=54,legs=LEGS):
    m=Image.new('L',(N,N),0); d=ImageDraw.Draw(m)
    for l in legs:
        for p in both(list(l)): line(d,p,w,255)
    d.ellipse((410,340,614,560),255); d.ellipse((350,520,674,880),255); return m
def glow(i,m,c=G,r=26,k=.55):
    a=m.filter(ImageFilter.GaussianBlur(r)).point(lambda v:int(v*k)); i.alpha_composite(Image.merge('RGBA',[Image.new('L',(N,N),v) for v in c]+[ImageChops.multiply(a,i.getchannel('A'))]))
def letters(i,m,cell,chars,seed=3,dim=D):
    random.seed(seed); t=Image.new('RGBA',(N,N),dim+(255,)); d=ImageDraw.Draw(t); f=font(int(cell*1.5))
    for y in range(0,N,int(cell*1.18)):
        for x in range(0,N,int(cell*.86)): d.text((x,y),random.choice(chars),random.choice([G,G,G,L]),f)
    i.paste(t,(0,0),m)
def eyes(d,c=L):
    for x,y,r in ((482,415,17),(542,415,17),(450,440,10),(574,440,10)): d.ellipse((x-r,y-r,x+r,y+r),c)
def v1(): # big letters: they stay readable
    i=base(); m=shape(70); glow(i,m); letters(i,m,62,'01{}<>#$/%&@'); return i
def v2(): # a circuit board
    i=base(); m=Image.new('L',(N,N),0); d=ImageDraw.Draw(m)
    for l in CIRC:
        for p in both(l): line(d,p,34,255)
    glow(i,m); i.paste(Image.new('RGBA',(N,N),G+(255,)),(0,0),m); d=ImageDraw.Draw(i)
    for l in CIRC:
        for p in both(l): x,y=p[-1]; d.ellipse((x-42,y-42,x+42,y+42),G); d.ellipse((x-19,y-19,x+19,y+19),BG)
    d.rounded_rectangle((420,350,604,550),44,G); d.rounded_rectangle((350,545,674,880),70,D,G,26); d.rounded_rectangle((430,630,594,795),26,G); eyes(d,BG); return i
def v3(): # a prompt on the abdomen
    i=base(); m=shape(50); glow(i,m); i.paste(Image.new('RGBA',(N,N),G+(255,)),(0,0),m); d=ImageDraw.Draw(i); d.ellipse((378,548,646,852),BG); d.line([(440,640),(520,705),(440,770)],L,34,joint='curve'); d.line([(535,775),(600,775)],L,34); eyes(d,BG); return i
def v4(): # a broken signal
    i=base(); m=shape(56)
    def torn(k):
        r=Image.new('L',(N,N),0)
        for a,b,s in ((0,250,0),(250,330,46),(330,560,0),(560,610,-60),(610,745,0),(745,800,38),(800,N,0)): r.paste(m.crop((0,a,N,b)),(s+k,a))
        return r
    lay=Image.merge('RGB',(torn(-20),torn(0),torn(20))); lay=Image.composite(lay,Image.new('RGB',(N,N),BG),torn(0).point(lambda v:v).filter(ImageFilter.MaxFilter(3))) if False else lay
    r,g,b=lay.split(); a=ImageChops.lighter(ImageChops.lighter(r,g),b); glow(i,a,r=22,k=.4)
    col=Image.merge('RGB',(r.point(lambda v:int(v*.75)),g.point(lambda v:int(v*.95)),b.point(lambda v:int(v*.72)))); both_=ImageChops.multiply(r,b); col=Image.composite(Image.new('RGB',(N,N),G),col,both_)
    i.paste(col,(0,0),a); d=ImageDraw.Draw(i)
    lines=Image.new('L',(N,N),0); q=ImageDraw.Draw(lines)
    for y in range(30,N-30,34): q.line([(30,y),(N-30,y)],255,9)
    i.paste(Image.new('RGBA',(N,N),BG+(255,)),(0,0),ImageChops.multiply(lines,a)); q=ImageDraw.Draw(i); q.ellipse((342,512,682,888),G); q.ellipse((374,544,650,856),BG)
    ink=Image.new('L',(N,N),0); k=ImageDraw.Draw(ink)
    for p in ([(440,628),(520,700),(440,772)],[(540,784),(604,784)]): line(k,p,44,255)
    glow(i,ink,r=16,k=.6); i.paste(Image.new('RGBA',(N,N),L+(255,)),(0,0),ink)
    return i
def v5(): # pixels
    s=32; m=shape(62).resize((s,s),Image.BOX).point(lambda v:255 if v>105 else 0); i=base(); big=m.resize((N,N),0); glow(i,big); d=ImageDraw.Draw(i); q=N//s; random.seed(5)
    for y in range(s):
        for x in range(s):
            if m.getpixel((x,y)): c=random.choice([G,G,(48,190,96),L]); d.rectangle((x*q+3,y*q+3,x*q+q-4,y*q+q-4),c)
    return i
def v6(): # letters inside a bright outline
    i=base(); m=shape(66); glow(i,m,r=34,k=.7); i.paste(Image.new('RGBA',(N,N),G+(255,)),(0,0),m); inner=m.filter(ImageFilter.MinFilter(17)); i.paste(Image.new('RGBA',(N,N),BG+(255,)),(0,0),inner); letters(i,m.filter(ImageFilter.MinFilter(25)),46,'01<>{}#/$',dim=(12,44,26)); d=ImageDraw.Draw(i); eyes(d,(255,150,50)); return i
def small(s): # drawn by the pixel grid; one leg is one pixel wide
    i=base().resize((s,s),Image.LANCZOS); d=ImageDraw.Draw(i); k=s/32
    for l in LEGS:
        for p in both(list(l)): d.line([(round(x/N*s-.5),round(y/N*s-.5)) for x,y in p],G,max(1,round(1.6*k)))
    c=(s-1)/2; d.ellipse((c-3*k,10.5*k,c+3*k,17*k),L); d.ellipse((c-4.6*k,16*k,c+4.6*k,27*k),G); return i
V=[('1 big letters',v1),('2 circuit board',v2),('3 terminal >_',v3),('4 glitch',v4),('5 pixels',v5),('6 outline and amber eyes',v6)]
if __name__=='__main__':
    W=1500; s=Image.new('RGB',(W,2*640),(243,243,243)); d=ImageDraw.Draw(s); f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',22)
    for n,(name,v) in enumerate(V):
        i=v(); i.save(f'v{n+1}.png'); x,y=n%3*500,n//3*640; d.rectangle((x,y+400,x+500,y+640),(31,31,31)); d.text((x+24,y+8),name,(40,40,40),f); big=i.resize((340,340),Image.LANCZOS); s.paste(big,(x+24,y+46),big)
        for z,(px,py) in {64:(385,60),48:(385,150),32:(385,220),24:(385,270),16:(385,310)}.items(): q=i.resize((z,z),Image.LANCZOS); s.paste(q,(x+px,y+py),q)
        ox=x+24
        for z in (128,64,48,32,24,16): q=i.resize((z,z),Image.LANCZOS); s.paste(q,(ox,y+430),q); ox+=z+16
    s.save('sheet.png')
