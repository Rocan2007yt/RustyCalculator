"""Genera los iconos del proyecto desde assets/logo-sin-fondo.png.

Uso:  python packaging/generate_icon.py
Requiere Pillow (solo empaquetado, no es dependencia de la app):
    python -m pip install Pillow
Salidas: assets/icon.png, assets/icon.ico, assets/icon.icns
         y android/res/mipmap-*/ic_launcher.png
"""
import io
import struct
from pathlib import Path

try:
    from PIL import Image
except ImportError:
    raise SystemExit(
        "Falta Pillow. Instálalo con: python -m pip install Pillow"
    )

ROOT = Path(__file__).resolve().parent.parent
MASTER = ROOT / "assets" / "logo-sin-fondo.png"

ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
ANDROID_SIZES = (
    ("mipmap-mdpi", 48),
    ("mipmap-hdpi", 72),
    ("mipmap-xhdpi", 96),
    ("mipmap-xxhdpi", 144),
    ("mipmap-xxxhdpi", 192),
)
# Margen transparente por lado en Android para que la máscara del
# lanzador no recorte las esquinas del logo.
ANDROID_MARGIN = 0.12


def redimensionado(master, size):
    return master.resize((size, size), Image.LANCZOS)


def png_bytes(img):
    buffer = io.BytesIO()
    img.save(buffer, format="PNG")
    return buffer.getvalue()


def icns_bytes(master):
    # ic09 = 512x512 PNG, ic07 = 128x128 PNG
    entradas = b""
    for tag, size in ((b"ic09", 512), (b"ic07", 128)):
        datos = png_bytes(redimensionado(master, size))
        entradas += tag + struct.pack(">I", len(datos) + 8) + datos
    return b"icns" + struct.pack(">I", len(entradas) + 8) + entradas


def icono_android(master, size):
    lienzo = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    interior = round(size * (1 - 2 * ANDROID_MARGIN))
    escalado = redimensionado(master, interior)
    desplazamiento = (size - interior) // 2
    lienzo.paste(escalado, (desplazamiento, desplazamiento), escalado)
    return lienzo


def main():
    if not MASTER.is_file():
        raise SystemExit(f"No existe el maestro del icono: {MASTER}")

    master = Image.open(MASTER).convert("RGBA")
    assets = ROOT / "assets"
    assets.mkdir(exist_ok=True)

    redimensionado(master, 512).save(assets / "icon.png", format="PNG")
    master.save(
        assets / "icon.ico",
        format="ICO",
        sizes=[(size, size) for size in ICO_SIZES],
    )
    (assets / "icon.icns").write_bytes(icns_bytes(master))

    for nombre, size in ANDROID_SIZES:
        carpeta = ROOT / "android" / "res" / nombre
        carpeta.mkdir(parents=True, exist_ok=True)
        icono_android(master, size).save(carpeta / "ic_launcher.png", format="PNG")

    print("Iconos generados en assets/ y android/res/")


if __name__ == "__main__":
    main()
