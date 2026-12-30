"""Каталог вбрання звірів і коней: бере знімки /tmp/st_*.png і описи з rust/src/kit.rs."""
import re,sys
from reportlab.pdfgen import canvas
from reportlab.lib.utils import ImageReader
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import Paragraph
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.colors import HexColor
from PIL import Image
import io,os
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
pdfmetrics.registerFont(TTFont('A',R+'/game/assets/fonts/Alegreya.ttf'))
BOLD='AB' if os.path.exists('/tmp/AlegreyaB.ttf') else 'A'
if BOLD=='AB': pdfmetrics.registerFont(TTFont('AB','/tmp/AlegreyaB.ttf'))
src=open(R+'/rust/src/kit.rs').read()
P=re.findall(r'Piece\("(\w+)", "(\w+)", "(\w+)", "([^"]+)", "([^"]+)", "(\w*)", (\d+)\)',src)
ST={'init':'ініціатива','mana_max':'мана','hp':"здоров'я",'atk':'атака','magic':'магія','regen':"здоров'я щораунду",'def':'захист','dmg':'шкода','lead':'лідерство'}
SL={'neck':'Шия','back':'Спина','head':'Голова'}
W,H=842,595
BG=HexColor('#%02x%02x%02x'%Image.open('/tmp/st_p_c_bell.png').convert('RGB').getpixel((3,3)))
INK=HexColor('#1d1a15'); PALE=HexColor('#f4efe2'); GOLD=HexColor('#f0c667'); DEEP=HexColor('#2b2720')
out=sys.argv[1]; c=canvas.Canvas(out,pagesize=(W,H)); c.setTitle('Попіл і Присяга: вбрання звірів і коні'); c.setAuthor('Попіл і Присяга 3.5')
def img(n,x,y,w,h,crop=None):
    i=Image.open(f'/tmp/st_{n}.png').convert('RGB')
    r=w/h; a,b=i.size
    if a/b>r: k=int(b*r); i=i.crop(((a-k)//2,0,(a+k)//2,b))
    else: k=int(a/r); i=i.crop((0,(b-k)//2,a,(b+k)//2))
    f=io.BytesIO(); i.save(f,'JPEG',quality=91); f.seek(0); c.drawImage(ImageReader(f),x,y,w,h)
def fit(n,x,y,w,h):
    i=Image.open(f'/tmp/st_{n}.png').convert('RGB'); a,b=i.size; k=min(w/a,h/b); f=io.BytesIO(); i.save(f,'JPEG',quality=91); f.seek(0); c.drawImage(ImageReader(f),x+(w-a*k)/2,y+(h-b*k)/2,a*k,b*k)
def text(t,x,y,w,size,col,font='A',lead=1.22,align=0):
    p=Paragraph(t,ParagraphStyle('s',fontName=font,fontSize=size,leading=size*lead,textColor=col,alignment=align)); _,h=p.wrap(w,900); p.drawOn(c,x,y-h); return y-h
def page(col=BG): c.setFillColor(col); c.rect(0,0,W,H,stroke=0,fill=1)
def stat(p): return 'Знахідки вдвічі більші' if p[5]=='find' else f'+{p[6]} {ST[p[5]]}'
def cell(p,x,y,w,h):
    img('p_'+p[0],x,y+62,w,h-62)
    c.setFillColor(DEEP); c.rect(x,y,w,62,stroke=0,fill=1)
    q=text(p[3],x+11,y+56,w-22,14.5,GOLD,BOLD,1.1)
    q=text(p[4],x+11,q-1,w-22,10.6,PALE,lead=1.16)
    s=f'{SL[p[2]]}: {stat(p)}'; tw=pdfmetrics.stringWidth(s,'A',10.5)+16
    c.setFillColor(DEEP); c.rect(x,y+h-20,tw,20,stroke=0,fill=1); c.setFillColor(PALE); c.setFont('A',10.5); c.drawString(x+8,y+h-14,s)
# обкладинка
page(); img('p_s_bone',300,0,W-300,H)
text('Попіл<br/>і Присяга',44,H-70,330,46,PALE,BOLD,1.0)
text('Вбрання звірів і вигляди коней',44,H-190,250,22,INK,BOLD,1.12)
text('Доповнення 3.5. Знімки зроблено з моделей гри.',44,H-260,220,13,INK)
c.showPage()
PET=[('cat','Кеп, лісовий кіт'),('jay','Жарка, жар-сойка'),('pup','Сірко, вовченя'),('chick',"Кремінчик, кам'яне грифеня")]
g=10
for k,t in PET:
    l=[p for p in P if p[1]==k]
    for i in range(0,len(l),5):
        page(); part=l[i:i+5]
        text(t+(' (далі)' if i else ''),24,H-13,700,25,PALE,BOLD,1.0)
        top=H-50; h=(top-14-g)/2
        w3=(W-48-2*g)/3
        for j in range(3): cell(part[j],24+j*(w3+g),14+h+g,w3,h)
        for j in range(3,5): cell(part[j],24+(j-3)*(w3+g),14,w3,h)
        x=24+2*(w3+g)
        if i==0:
            for j,lv in enumerate((1,15,30)):
                y=14+(2-j)*(h/3); fit(f'g_{k}{lv}',x+62,y,w3-62,h/3)
                text(f'Рівень<br/><font size="22">{lv}</font>',x+4,y+h/3-14,58,11,INK,BOLD,1.6)
        else:
            text('Одна річ на шию, одна на спину, одна на голову: їх можна поєднувати.',x+10,14+h-30,w3-20,17,INK,'A',1.25)
            text('Бонус діє, коли звір поруч із героєм.',x+10,14+h-130,w3-20,17,INK,'A',1.25)
        c.showPage()
for p in [p for p in P if p[1]=='horse']:
    page()
    img('p_'+p[0],0,0,540,H)
    text(p[3],560,H-40,262,34,PALE,BOLD,1.0)
    text(p[4],560,H-118,250,15,INK,lead=1.25)
    if p[0]=='s_bone':
        img('q_s_bone',552,205,276,190); img('r_bone1',552,14,276,184)
    else: img('q_'+p[0],552,70,276,250)
    c.showPage()
c.save()
