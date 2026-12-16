#!/usr/bin/env python3
"""Gera assets/logo.svg, assets/print.png e assets/demo.gif (PIL, offline)."""
import pathlib
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
CFG = {'num': '298', 'pill': 'ARA 298 · 127.0.0.1:2980', 'title': 'Cartas & Correspondências', 'subtitle': 'Caixa de cartas — ocasiões, rascunhos e fila de envio', 'stats': [('8', 'cartas'), ('4', 'rascunhos'), ('2', 'prontas'), ('962', 'palavras')], 'rows': [('Para Vó fictícia Lúcia', 'aniversário · pronta há 9 dias', 0.9), ('Para Irmão fictício Tomás', 'reconciliação · rascunho', 0.62), ('Para Prima fictícia Beatriz', 'mudança de cidade · rascunho', 0.48), ('Para Vizinha fictícia Dona Cida', 'agradecimento · pronta', 0.75)], 'bg': (22, 17, 11), 'glow': (217, 164, 65), 'card': (42, 33, 20), 'card_hi': (66, 50, 28), 'border': (107, 83, 38), 'track': (52, 40, 24), 'accent': (232, 200, 122), 'text': (245, 236, 215), 'muted': (201, 184, 150), 'bg_hex': '#16110b', 'accent_hex': '#e8c87a', 'muted_hex': '#c9b896'}

def font(size, bold=False):
    for path in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                 "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"]:
        try: return ImageFont.truetype(path, size)
        except Exception: pass
    return ImageFont.load_default()

def frame(step=0):
    W,H=1100,640
    img=Image.new("RGB",(W,H),CFG["bg"]); d=ImageDraw.Draw(img,"RGBA")
    # brilho radial simples
    for r in range(420,0,-40):
        d.ellipse([W-180-r,-180-r,W-180+r,-180+r],fill=CFG["glow"]+(10,))
    d.rounded_rectangle([36,30,300,66],18,fill=CFG["card"],outline=CFG["accent"])
    d.text((54,40),CFG["pill"],font=font(17,True),fill=CFG["accent"])
    d.text((36,84),CFG["title"],font=font(46,True),fill=CFG["text"])
    d.text((38,142),CFG["subtitle"],font=font(20),fill=CFG["muted"])
    x=36
    for value,label in CFG["stats"]:
        d.rounded_rectangle([x,190,x+240,300],24,fill=CFG["card"],outline=CFG["accent"])
        d.text((x+22,206),str(value),font=font(52,True),fill=CFG["accent"])
        d.text((x+22,268),label,font=font(17),fill=CFG["muted"]); x+=262
    y=330
    for i,(name,detail,bar) in enumerate(CFG["rows"]):
        hi = (i==step%len(CFG["rows"]))
        d.rounded_rectangle([36,y,1064,y+62],20,fill=CFG["card_hi"] if hi else CFG["card"],outline=CFG["accent"] if hi else CFG["border"])
        d.text((58,y+10),name,font=font(21,True),fill=CFG["text"])
        d.text((58,y+36),detail,font=font(15),fill=CFG["muted"])
        bw=int(300*bar)
        d.rounded_rectangle([720,y+22,1020,y+40],9,fill=CFG["track"])
        d.rounded_rectangle([720,y+22,720+bw,y+40],9,fill=CFG["accent"])
        y+=76
    return img

def main():
    assets=ROOT/"assets"; assets.mkdir(exist_ok=True)
    logo=f'''<svg xmlns="http://www.w3.org/2000/svg" width="220" height="220" viewBox="0 0 220 220"><rect width="220" height="220" rx="48" fill="{CFG["bg_hex"]}"/><circle cx="110" cy="96" r="52" fill="none" stroke="{CFG["accent_hex"]}" stroke-width="10"/><text x="110" y="112" text-anchor="middle" font-family="Georgia,serif" font-size="44" font-weight="bold" fill="{CFG["accent_hex"]}">{CFG["num"]}</text><text x="110" y="182" text-anchor="middle" font-family="sans-serif" font-size="17" fill="{CFG["muted_hex"]}">ARA {CFG["num"]}</text></svg>\n'''
    (assets/"logo.svg").write_text(logo,encoding="utf-8")
    frame(0).save(assets/"print.png")
    frames=[frame(i) for i in range(len(CFG["rows"]))]
    frames[0].save(assets/"demo.gif",save_all=True,append_images=frames[1:],duration=900,loop=0)
    print("assets gerados:",assets)

if __name__=="__main__": main()
