#!/usr/bin/env python3
"""Gera assets/demo.gif e assets/print.png (820x460) desenhando a
recepção do ARA 465 — Fuso com PIL: relógios de parede girando,
chaves pendurando no quadro e o livro de hóspedes com os valores
reais da demo (21 achados, nota 17/100, viradas de 2026)."""

import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LARG, ALT = 820, 460

MADEIRA = (58, 42, 28)
MADEIRA_ESCURA = (46, 32, 19)
LATAO = (201, 164, 92)
LATAO_CLARO = (232, 207, 154)
CREME = (247, 239, 219)
PAPEL = (255, 250, 240)
TINTA = (43, 33, 24)
VINHO = (109, 36, 48)
VERMELHO = (140, 47, 57)
AMBAR = (176, 125, 43)
VERDE = (63, 109, 90)

SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF_I = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Italic.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def relogio(d, cx, cy, r, hora, minuto, segundo, cidade):
    d.ellipse([cx - r - 5, cy - r - 5, cx + r + 5, cy + r + 5], fill=(74, 53, 32))
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=PAPEL, outline=LATAO, width=2)
    for i in range(12):
        a = i * math.pi / 6
        r1 = r - (9 if i % 3 == 0 else 6)
        d.line(
            [cx + r1 * math.sin(a), cy - r1 * math.cos(a),
             cx + (r - 3) * math.sin(a), cy - (r - 3) * math.cos(a)],
            fill=(107, 74, 47), width=3 if i % 3 == 0 else 2,
        )
    def ponteiro(angulo, comp, cor, largura):
        d.line([cx, cy, cx + comp * math.sin(angulo), cy - comp * math.cos(angulo)],
               fill=cor, width=largura)
    ponteiro(((hora % 12) + minuto / 60) * math.pi / 6, r * 0.52, TINTA, 5)
    ponteiro((minuto + segundo / 60) * math.pi / 30, r * 0.78, TINTA, 3)
    ponteiro(segundo * math.pi / 30, r * 0.85, VERMELHO, 2)
    d.ellipse([cx - 4, cy - 4, cx + 4, cy + 4], fill=(138, 106, 47))
    # plaquinha de latão
    f = fonte(SERIF, 11)
    largura = d.textlength(cidade, font=f) + 18
    d.rectangle([cx - largura / 2, cy + r + 10, cx + largura / 2, cy + r + 28], fill=LATAO)
    d.text((cx, cy + r + 19), cidade, font=f, fill=(58, 42, 18), anchor="mm")


def chave(d, cx, cy, cor_etiqueta, balanco):
    dx = math.sin(balanco) * 3
    d.ellipse([cx - 3, cy - 3, cx + 3, cy + 3], fill=LATAO_CLARO)
    d.ellipse([cx + dx - 6, cy + 4, cx + dx + 6, cy + 16], outline=LATAO, width=3)
    d.line([cx + dx, cy + 16, cx + dx, cy + 38], fill=LATAO, width=4)
    d.line([cx + dx, cy + 31, cx + dx + 7, cy + 31], fill=LATAO, width=4)
    d.line([cx + dx, cy + 38, cx + dx + 6, cy + 38], fill=LATAO, width=4)
    d.rectangle([cx + dx - 11, cy + 42, cx + dx + 11, cy + 53], fill=cor_etiqueta)


def quadro(t, total):
    img = Image.new("RGB", (LARG, ALT), MADEIRA)
    d = ImageDraw.Draw(img)
    # tábuas da parede
    for x in range(0, LARG, 118):
        d.line([x, 0, x, ALT], fill=MADEIRA_ESCURA, width=2)
    # placa
    d.rectangle([190, 14, 630, 74], fill=(61, 44, 27), outline=LATAO, width=2)
    d.text((410, 30), "H O T E L   ·   R E C E P Ç Ã O", font=fonte(SERIF, 12),
           fill=LATAO, anchor="mm")
    d.text((410, 56), "ARA 465 · FUSO", font=fonte(SERIF, 27), fill=LATAO_CLARO, anchor="mm")
    # relógios: o tempo anda de verdade entre quadros
    base = t * 47  # segundos decorridos por quadro
    cidades = [("SÃO PAULO", 10), ("NOVA YORK", 8), ("LONDRES", 13), ("TÓQUIO", 22)]
    for i, (cidade, hora0) in enumerate(cidades):
        total_s = hora0 * 3600 + 8 * 60 + base
        relogio(d, 118 + i * 195, 140, 52,
                (total_s // 3600) % 24, (total_s // 60) % 60, total_s % 60, cidade)
    # quadro de chaves (esquerda)
    d.rectangle([26, 232, 408, 432], fill=(70, 50, 25), outline=MADEIRA_ESCURA, width=5)
    d.text((217, 250), "QUADRO DE CHAVES", font=fonte(SERIF, 14), fill=LATAO_CLARO, anchor="mm")
    riscos = [VERMELHO] * 8 + [AMBAR] * 11 + [VERDE] * 2
    penduradas = min(21, int(21 * min(1.0, t / (total * 0.55))))
    for i in range(21):
        col, lin = i % 7, i // 7
        cx, cy = 58 + col * 52, 268 + lin * 52
        d.rectangle([cx - 23, cy - 8, cx + 23, cy + 48], fill=MADEIRA_ESCURA)
        d.text((cx, cy - 1), str(i + 1), font=fonte(SERIF, 10), fill=LATAO, anchor="mm")
        if i < penduradas:
            chave(d, cx, cy + 6, riscos[i], t * 0.7 + i)
    # livro de hóspedes (direita)
    d.rectangle([432, 232, 794, 432], fill=CREME, outline=(184, 166, 126), width=2)
    d.rectangle([432, 232, 446, 432], fill=VINHO)
    for y in range(288, 432, 24):
        d.line([446, y, 794, y], fill=(227, 213, 180), width=1)
    d.text((620, 252), "LIVRO DE HÓSPEDES", font=fonte(SERIF, 14), fill=VINHO, anchor="mm")
    linhas = [
        ("Nota do relógio: 17/100", SERIF_B, 17, VINHO),
        ("21 achados · alto 8 · médio 11 · baixo 2", SERIF, 14, TINTA),
        ("datetime.now() sem fuso — pedidos.py:6", MONO, 12.5, TINTA),
        ('strptime "%d/%m/%Y" ambíguo — pedidos.py:10', MONO, 12.5, TINTA),
        ("timedelta(hours=24) na virada — pedidos.py:14", MONO, 12.5, TINTA),
        ("2026-03-08 adianta: o dia tem 23h", SERIF, 14, VERMELHO),
        ("2026-11-01 atrasa: o dia tem 25h", SERIF, 14, VERMELHO),
    ]
    visiveis = min(len(linhas), 1 + int(len(linhas) * min(1.0, t / (total * 0.7))))
    for i, (texto, caminho, tamanho, cor) in enumerate(linhas[:visiveis]):
        d.text((462, 282 + i * 24), texto, font=fonte(caminho, int(tamanho)),
               fill=cor, anchor="lm")
    # sino do balcão
    bx, by = 770, 446
    d.pieslice([bx - 20, by - 18, bx + 20, by + 14], 180, 360, fill=LATAO, outline=(138, 106, 47))
    d.rectangle([bx - 23, by - 2, bx + 23, by + 3], fill=(138, 106, 47))
    d.ellipse([bx - 3, by - 22, bx + 3, by - 16], fill=LATAO_CLARO)
    d.text((26, 446), "Cada hora, no seu fuso.", font=fonte(SERIF_I, 14),
           fill=LATAO_CLARO, anchor="lm")
    return img


def main():
    total = 30
    quadros = [quadro(t, total) for t in range(total)]
    # segura o quadro final por mais tempo
    quadros += [quadros[-1]] * 6
    destino_gif = os.path.join(RAIZ, "assets", "demo.gif")
    destino_png = os.path.join(RAIZ, "assets", "print.png")
    quadros[0].save(
        destino_gif, save_all=True, append_images=quadros[1:],
        duration=110, loop=0, optimize=True,
    )
    quadros[-1].save(destino_png)
    print("demo.gif e print.png escritos em assets/ (820x460)")


if __name__ == "__main__":
    main()
