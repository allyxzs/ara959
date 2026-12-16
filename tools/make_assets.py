#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) a partir da saída
REAL de `./bin/ara959 demo` — erros RMS parseados na hora.
Cena: laboratório com braço robótico sobre manequim de treino."""
import math
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
L, A = 820, 460
FD = "/usr/share/fonts/truetype/dejavu/"
SERIF_B = lambda t: ImageFont.truetype(FD + "DejaVuSerif-Bold.ttf", t)  # noqa: E731
SERIF = lambda t: ImageFont.truetype(FD + "DejaVuSerif.ttf", t)  # noqa: E731
MONO = lambda t: ImageFont.truetype(FD + "DejaVuSansMono.ttf", t)  # noqa: E731


def ler_demo():
    saida = subprocess.run([str(RAIZ / "bin" / "ara959"), "demo"],
                           capture_output=True, text=True, check=True, cwd=RAIZ).stdout
    sem = re.search(r"erro_rms_sem_assistencia_mm: ([\d.]+)", saida).group(1)
    com = re.search(r"erro_rms_com_assistencia_mm: ([\d.]+)", saida).group(1)
    reducao = re.search(r"reducao_pct: (-?[\d.]+)", saida).group(1)
    if "Não opera ninguém" not in saida:
        sys.exit("demo sem a ressalva obrigatória")
    return sem, com, reducao


def cena(sem, com, reducao, t=1.2):
    img = Image.new("RGB", (L, A), (232, 240, 238))
    d = ImageDraw.Draw(img, "RGBA")
    d.rectangle([0, 356, 610, A], fill=(207, 224, 220))
    for tx in range(0, 611, 76):
        d.line([tx, 356, tx, A], fill=(180, 204, 198), width=2)
    # Luminária cirúrgica e cone de luz.
    d.line([305, 64, 305, 104], fill=(125, 154, 148), width=8)
    d.ellipse([225, 100, 385, 140], fill=(244, 248, 247), outline=(125, 154, 148), width=4)
    for dx in (-46, -16, 16, 46):
        d.ellipse([305 + dx - 10, 112, 305 + dx + 10, 132], fill=(255, 233, 168),
                  outline=(217, 184, 74), width=2)
    d.polygon([(245, 140), (365, 140), (430, 320), (180, 320)], fill=(255, 233, 168, 60))
    # Mesa e manequim de treino com alvo.
    d.rounded_rectangle([110, 322, 500, 346], 6, fill=(157, 184, 178))
    d.rectangle([170, 346, 194, 430], fill=(125, 154, 148))
    d.rectangle([416, 346, 440, 430], fill=(125, 154, 148))
    d.pieslice([150, 246, 460, 380], 180, 360, fill=(232, 195, 154), outline=(196, 154, 108), width=4)
    d.rectangle([150, 312, 460, 324], fill=(232, 195, 154))
    d.ellipse([118, 276, 182, 340], fill=(232, 195, 154), outline=(196, 154, 108), width=4)
    d.ellipse([280, 272, 330, 322], outline=(192, 57, 43), width=3)
    d.ellipse([301, 293, 309, 301], fill=(192, 57, 43))
    d.text((248, 250), "alvo do treino", font=SERIF(13), fill=(138, 74, 43))
    # Braço robótico articulado, ponta perseguindo o alvo.
    px = 305 + math.cos(t * 0.94) * 24 + math.sin(t * 56) * 2
    py = 297 + math.sin(t * 0.94) * 14 + math.cos(t * 56) * 1.5
    d.rounded_rectangle([508, 272, 584, 430], 10, fill=(220, 235, 232),
                        outline=(125, 154, 148), width=4)
    d.ellipse([530, 292, 562, 324], fill=(20, 112, 122))
    d.text((512, 436), "base do braço", font=MONO(12), fill=(61, 107, 102))
    d.line([546, 308, 452, 168], fill=(185, 210, 204), width=30)
    d.ellipse([428, 144, 476, 192], fill=(20, 112, 122))
    d.line([452, 168, px, py - 52], fill=(185, 210, 204), width=22)
    d.ellipse([px - 14, py - 66, px + 14, py - 38], fill=(20, 112, 122))
    d.line([px, py - 52, px, py], fill=(90, 110, 106), width=5)
    d.line([px - 7, py, px, py + 12], fill=(90, 110, 106), width=4)
    d.line([px + 7, py, px, py + 12], fill=(90, 110, 106), width=4)
    d.ellipse([px - 4, py - 4, px + 4, py + 4], fill=(255, 211, 77))
    # Monitor com curvas esquemáticas do erro.
    d.rounded_rectangle([26, 150, 196, 262], 8, fill=(18, 60, 58),
                        outline=(125, 154, 148), width=5)
    d.text((40, 162), "erro (mm) × tempo", font=MONO(11), fill=(168, 216, 210))
    for fase, amp, cor in [(0.0, 26, (224, 120, 86)), (1.3, 13, (87, 196, 173))]:
        pontos = [(40 + i * 3.6, 222 - amp * abs(math.sin(i * 0.55 + fase)))
                  for i in range(40)]
        d.line(pontos, fill=cor, width=3)
    d.text((40, 236), "sem × com assistência", font=MONO(10), fill=(168, 216, 210))
    d.line([111, 262, 111, 322], fill=(125, 154, 148), width=7)
    d.text((26, 12), "ARA 959 · Laboratório de Treino", font=SERIF_B(24), fill=(18, 60, 58))
    d.text((26, 42), "Cirurgia Robótica — SIMULAÇÃO, manequim fictício, não opera ninguém",
           font=SERIF(13), fill=(61, 107, 102))
    d.rectangle([626, 64, 796, 434], fill=(244, 248, 247), outline=(157, 184, 178), width=2)
    d.text((642, 80), "CONSOLE DE TREINO", font=MONO(12), fill=(20, 112, 122))
    linhas = ["escala     3:1", "filtro     8 Hz", "latência   10 ms",
              "tremor     0,35 mm", "", f"RMS sem    {sem} mm",
              f"RMS com    {com} mm", f"redução    {reducao}%", "",
              "pesquisa/treino:", "não opera", "ninguém"]
    for i, linha in enumerate(linhas):
        d.text((642, 112 + i * 21), linha, font=MONO(13), fill=(18, 60, 58))
    return img


def main():
    dados = ler_demo()
    cena(*dados).save(RAIZ / "assets" / "print.png")
    quadros = [cena(*dados, t=p / 4) for p in range(24)]
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)
    print("assets gerados: print.png + demo.gif (24 quadros)")


if __name__ == "__main__":
    main()
