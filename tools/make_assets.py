#!/usr/bin/env python3
"""Desenha assets/print.png e assets/demo.gif refletindo a UI escura real (PIL)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
BG = (18, 13, 32); ACENTO = (212, 160, 23); CLARO = (245, 197, 66); TEXTO = (240, 238, 255); MUTED = (168, 160, 200)
TITULO = 'Central Suprema'; SUB = 'catálogo e hub da família ARA 1xx'; NUMEROS = [('99', 'agentes 100–198'), ('8', 'faixas temáticas'), ('199', 'a central')]; CARTOES = [('100', 'Lógica Básica'), ('150', 'Corpo em Movimento'), ('198', 'Carreira em Tech')]

def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()

def cartao(d, xy, r=22, fill=(255,255,255,14), outline=None):
    d.rounded_rectangle(xy, radius=r, fill=fill, outline=outline or ACENTO+(90,), width=2)

def heroi(d, caixa, t):
    x0,y0,x1,y1 = caixa
    # hub: grade de cartões acendendo em cascata com t
    cols,rows=5,4; cw=(x1-x0-90)/cols; ch=(y1-y0-110)/rows
    for r in range(rows):
        for c in range(cols):
            idx=r*cols+c; aceso=idx/19<=t
            x=x0+45+c*cw; y=y0+45+r*ch
            d.rounded_rectangle([x,y,x+cw-12,y+ch-12],radius=14,fill=ACENTO+(120,) if aceso else (255,255,255,16),outline=ACENTO+(150,),width=2)
            d.text((x+12,y+10),str(100+idx*5),font=fonte(19,True),fill=(255,255,255) if aceso else MUTED)
            d.rounded_rectangle([x+12,y+ch-34,x+cw-34,y+ch-26],radius=4,fill=(255,255,255,70))
    d.text(((x0+x1)/2-110,y1-42),"99 agentes · 100–198",font=fonte(18,True),fill=CLARO)

def base(W,H,t):
    img = Image.new("RGB",(W,H),BG); d = ImageDraw.Draw(img,"RGBA")
    for i in range(28):
        d.ellipse([W*0.62+i*9,-H*0.45+i*7,W*1.25+i*9,H*0.35+i*7],fill=ACENTO+(4,))
    # pílulas de navegação
    x=48
    for i,rot in enumerate(["ARA 199","Fundamentos & Aprendizado","127.0.0.1:1990"]):
        w=30+len(rot)*11
        d.rounded_rectangle([x,36,x+w,72],radius=18,fill=ACENTO+(255,) if i==0 else (255,255,255,16))
        d.text((x+14,45),rot,font=fonte(17,True),fill=(255,255,255) if i==0 else TEXTO)
        x+=w+12
    d.text((48,96),TITULO,font=fonte(46,True),fill=TEXTO)
    d.text((48,152),SUB,font=fonte(20),fill=MUTED)
    caixa=(48,205,int(W*0.58),H-120)
    cartao(d,caixa); heroi(d,caixa,t)
    # números grandes
    nx=int(W*0.58)+28; nw=W-nx-48
    for i,(num,rot) in enumerate(NUMEROS):
        y=205+i*((H-325)//3)
        cartao(d,(nx,y,W-48,y+(H-325)//3-14))
        d.text((nx+24,y+16),num,font=fonte(42,True),fill=CLARO)
        d.text((nx+24,y+70),rot.upper(),font=fonte(15),fill=MUTED)
    # cartões inferiores
    cw=(W-96-28)//3
    for i,(tit,txt) in enumerate(CARTOES):
        x=48+i*(cw+14); y=H-96
        cartao(d,(x,y,x+cw,H-36),r=16)
        d.text((x+16,y+10),tit,font=fonte(17,True),fill=TEXTO)
        d.text((x+16,y+34),txt,font=fonte(14),fill=MUTED)
    return img

def main():
    os.makedirs(os.path.join(RAIZ,"assets"),exist_ok=True)
    base(1200,760,1.0).save(os.path.join(RAIZ,"assets","print.png"))
    quadros=[base(880,560,i/23) for i in range(24)]
    quadros[0].save(os.path.join(RAIZ,"assets","demo.gif"),save_all=True,append_images=quadros[1:],duration=110,loop=0)
    print("print.png e demo.gif gerados")

if __name__=="__main__":
    main()
