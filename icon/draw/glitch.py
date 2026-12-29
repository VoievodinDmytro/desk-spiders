# the chosen icon: a broken signal; the small sizes are drawn on their own pixel grid
from draw import *
import sys, struct, io
GRID={ # half of the legs by hand, from the middle outwards: x is counted from the axis
 32:([[(2,11),(4,8),(4,3)],[(3,12),(8,9),(12,5)],[(3,14),(8,15),(12,19)],[(3,16),(7,20),(8,27)]],(3,10,16),(5,16,27)),
 24:([[(1,8),(3,6),(3,2)],[(2,9),(6,7),(9,4)],[(2,10),(6,11),(9,14)],[(2,12),(5,15),(6,20)]],(2,7,12),(4,12,20)),
 20:([[(1,7),(2,5),(2,2)],[(2,8),(5,6),(7,3)],[(2,9),(5,10),(7,12)],[(2,10),(5,13),(5,17)]],(2,6,10),(3,10,17)),
 16:([[(1,5),(2,4),(2,1)],[(1,6),(4,5),(6,3)],[(1,7),(4,8),(6,10)],[(1,9),(4,11),(4,14)]],(1,5,8),(3,8,14))}
def tiny(s):
    i=base().resize((s,s),Image.LANCZOS); m=Image.new('L',(s,s),0); d=ImageDraw.Draw(m); h=s//2; legs,(hw,h0,h1),(aw,a0,a1)=GRID[s]
    for l in legs:
        for side in (0,1): d.line([(h-1-x if side else h+x,y) for x,y in l],255,2 if s==32 else 1)
    d.ellipse((h-1-hw,h0,h+hw,h1),255); d.ellipse((h-1-aw,a0,h+aw,a1),255)
    d.ellipse((h-1-aw+1,a0+1,h+aw-1,a1-1),0) # the abdomen is a black screen with a green rim
    ink={32: [(12, 19), (13, 19), (13, 20), (14, 20), (14, 21), (15, 21), (13, 22), (14, 22), (12, 23), (13, 23), (16, 24), (17, 24), (18, 24)], 24: [(10, 14), (11, 15), (12, 16), (11, 17), (10, 18), (12, 18), (13, 18)], 20: [(9, 12), (10, 13), (9, 14), (10, 15), (11, 15)], 16: [(7, 10), (8, 11), (7, 12)]}[s]
    solid=Image.new('L',(s,s),0); ImageDraw.Draw(solid).ellipse((h-1-aw,a0,h+aw,a1),255)
    def moved(z): r=Image.new('L',(s,s),0); r.paste(m,(z,0)); return ImageChops.subtract(r,solid)
    for z,col in ((-1,(225,45,65)),(1,(50,95,240))): i.paste(Image.new('RGBA',(s,s),col+(255,)),(0,0),moved(z))
    i.paste(Image.new('RGBA',(s,s),G+(255,)),(0,0),m)
    for q in ink: i.putpixel(q,L+(255,))
    return i
big=v4(); al={}
for z in (256,128,64,48): al[z]=big.resize((z,z),Image.LANCZOS)
for z in (32,24,20,16): al[z]=tiny(z)
def dib(i):
    s=i.width; b=i.convert('RGBA').transpose(Image.FLIP_TOP_BOTTOM).tobytes('raw','BGRA'); row=(s+31)//32*4
    return struct.pack('<IiiHHIIiiII',40,s,s*2,1,32,0,0,0,0,0,0)+b+bytes(row*s)
data=[]
for z,i in al.items():
    if z==256: q=io.BytesIO(); i.save(q,'PNG'); data.append((z,q.getvalue()))
    else: data.append((z,dib(i)))
off=6+16*len(data); h=struct.pack('<HHH',0,1,len(data)); body=b''
for z,b in data: h+=struct.pack('<BBBBHHII',z%256,z%256,0,0,1,32,len(b),off+len(body)); body+=b
open('glitch.ico','wb').write(h+body); Image.open('glitch.ico').load()
s=Image.new('RGB',(1300,560),(243,243,243)); d=ImageDraw.Draw(s); d.rectangle((0,280,1300,560),(31,31,31))
for y in (0,280):
    x=12
    for z,i in al.items(): s.paste(i,(x,y+12),i); x+=z+14
    x=430
    for z in (32,24,20,16): q=al[z].resize((z*6,z*6),0); s.paste(q,(x,y+82),q); x+=z*6+20
s.save('glitch.png')
