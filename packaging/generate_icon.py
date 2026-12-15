"""Genera los iconos del proyecto (PNG + .icns) sin dependencias externas.

Uso:  python packaging/generate_icon.py
Salidas: assets/icon.png, assets/icon.icns y android/res/mipmap-*/ic_launcher.png
"""
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

PURPURA = (124, 92, 240, 255)
VERDE = (52, 230, 140, 255)
BLANCO = (245, 247, 255, 255)
OSCURO = (13, 14, 20, 255)
TRANSPARENTE = (0, 0, 0, 0)


def en_rect_redondeado(x, y, x0, y0, x1, y1, r):
    if x < x0 or x > x1 or y < y0 or y > y1:
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def render(size):
    """Dibuja la calculadora con coordenadas normalizadas 0..512."""
    s = size / 512.0
    filas = []
    for py in range(size):
        fila = bytearray()
        y = py / s
        for px in range(size):
            x = px / s
            color = TRANSPARENTE
            if en_rect_redondeado(x, y, 16, 16, 496, 496, 104):
                color = PURPURA
            if en_rect_redondeado(x, y, 88, 88, 424, 216, 32):
                color = BLANCO
            # "12," en la pantalla: dos trazos verticales y una coma
            if 128 <= x <= 152 and 124 <= y <= 180:
                color = OSCURO
            if 176 <= x <= 200 and 124 <= y <= 180:
                color = OSCURO
            if 224 <= x <= 244 and 164 <= y <= 184:
                color = OSCURO
            # Cuadrícula de botones 3x3; el último es el "="
            for fila_i, cy in enumerate((280, 352, 424)):
                for col_i, cx in enumerate((144, 256, 368)):
                    if (x - cx) ** 2 + (y - cy) ** 2 <= 34**2:
                        color = VERDE if (fila_i, col_i) == (2, 2) else BLANCO
            fila += bytes(color)
        filas.append(bytes(fila))
    return filas


def png_bytes(size):
    filas = render(size)
    crudo = b"".join(b"\x00" + f for f in filas)

    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(crudo, 9))
        + chunk(b"IEND", b"")
    )


def icns_bytes():
    # ic09 = 512x512 PNG, ic07 = 128x128 PNG
    entradas = b""
    for tag, size in ((b"ic09", 512), (b"ic07", 128)):
        datos = png_bytes(size)
        entradas += tag + struct.pack(">I", len(datos) + 8) + datos
    return b"icns" + struct.pack(">I", len(entradas) + 8) + entradas


def main():
    (ROOT / "assets").mkdir(exist_ok=True)
    (ROOT / "assets" / "icon.png").write_bytes(png_bytes(512))
    (ROOT / "assets" / "icon.icns").write_bytes(icns_bytes())
    for nombre, size in (
        ("mipmap-mdpi", 48),
        ("mipmap-hdpi", 72),
        ("mipmap-xhdpi", 96),
        ("mipmap-xxhdpi", 144),
        ("mipmap-xxxhdpi", 192),
    ):
        carpeta = ROOT / "android" / "res" / nombre
        carpeta.mkdir(parents=True, exist_ok=True)
        (carpeta / "ic_launcher.png").write_bytes(png_bytes(size))
    print("Iconos generados en assets/ y android/res/")


if __name__ == "__main__":
    main()
