#!/usr/bin/env python3
"""Generate print.png, demo.gif and logo.svg (PIL only, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#e879f9";ACC2="#f0abfc";BG=(11,15,23);CARD=(24,32,48);TXT=(244,246,251);MUT=(174,184,202)
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try:return ImageFont.truetype(p,s)
    except Exception:return ImageFont.load_default()
def hx(c):return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(w,h,step=6):
    im=Image.new("RGB",(w,h),BG);d=ImageDraw.Draw(im,"RGBA")
    d.ellipse([w*0.62,-h*0.45,w*1.15,h*0.35],fill=hx(ACC)+(55,))
    d.rounded_rectangle([36,32,w-36,h-32],28,fill=CARD+(235,),outline=(255,255,255,45),width=2)
    d.text((64,58),"ARA 1223",font=font(28,True),fill=hx(ACC2))
    d.text((64,96),"Delivery Assistant",font=font(44,True),fill=TXT)
    d.text((64,150),"Turns delivery statuses into a prioritized queue of messages and",font=font(20),fill=MUT)
    labels=["EN","PT","ES"]
    for i,l in enumerate(labels):
        x=w-250+i*62;d.rounded_rectangle([x,54,x+50,88],17,fill=hx(ACC) if i==0 else (255,255,255,28))
        d.text((x+11,62),l,font=font(16,True),fill=(20,16,12) if i==0 else TXT)
    variant="phone"
    if variant=="rail":
        y=h*0.52;d.line([80,y,w-80,y],fill=(255,255,255,70),width=8)
        for i in range(4):
            x=90+i*(w-180)/3;d.ellipse([x-16,y-16,x+16,y+16],fill=hx(ACC if i==2 else ACC2))
        for i,s in enumerate(["Pickup","Transit","Last mile","Done"]):d.text((70+i*(w-180)/3,y+28),s,font=font(18),fill=MUT)
    elif variant=="map":
        for i in range(22):
            x=80+(i*97)%(w-170);y=215+(i*61)%(h-300);d.ellipse([x,y,x+16,y+16],fill=hx(ACC if i%3 else ACC2))
    elif variant=="phone":
        for i,s in enumerate(["Arriving soon","On the way","Delivered"]):
            x=w*0.55;y=200+i*74;d.rounded_rectangle([x,y,w-70,y+56],18,fill=(255,255,255,26),outline=hx(ACC2))
            d.text((x+20,y+16),"● "+s,font=font(19,True),fill=hx(ACC2))
    else:
        for i in range(10):
            x=64+i*(w-150)/10;d.rounded_rectangle([x,220,x+72,282],14,fill=hx(ACC) if i in (2,6) else (255,255,255,30))
            d.text((x+12,240),f"{8+i}:00",font=font(17,True),fill=(20,16,12) if i in (2,6) else TXT)
    for i in range(4):
        x=64+i*(w-170)/4;y=h-150;d.rounded_rectangle([x,y,x+(w-210)/4,y+86],18,fill=(255,255,255,22))
        bh=18+((i*23+step*9)%42);d.rounded_rectangle([x+16,y+58-bh,x+52,y+58],6,fill=hx(ACC))
        d.text((x+64,y+18),str(12+i*17+step),font=font(28,True),fill=TXT)
    return im
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1200,675).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(800,450,i) for i in range(6)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=420,loop=0)
    logo=f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><rect width="128" height="128" rx="28" fill="#0b0f17"/><circle cx="38" cy="64" r="14" fill="#e879f9"/><circle cx="90" cy="38" r="10" fill="#f0abfc"/><path d="M48 58 L82 42 M48 72 L84 88" stroke="#f0abfc" stroke-width="7" stroke-linecap="round"/><circle cx="92" cy="92" r="12" fill="#e879f9"/><text x="64" y="118" text-anchor="middle" font-family="sans-serif" font-size="15" font-weight="700" fill="#f4f6fb">1223</text></svg>\n'''
    open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
if __name__=="__main__":main()
