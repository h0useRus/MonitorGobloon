"""Renders the icon SVGs (written by tools/icons.mjs) into the PNGs and .ico the app embeds.

assets/icon/MonitorGobloon.svg -> MonitorGobloon.ico (all sizes), -256.png, -64.png, and the
website's site/img/icon.svg + icon-256.png; assets/icon/tray/<state>.svg -> tray/<state>-<n>.png
for n = 16, 20, 24, 32. Renders with headless Chrome (no SVG library needed), scales with
Pillow. Run from the repository root: python tools/icon.py
"""

import pathlib
import shutil
import subprocess
import tempfile

from PIL import Image

ICON = pathlib.Path("assets/icon")
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
TRAY = [16, 20, 24, 32]
RENDER = 1024


def render(svg: pathlib.Path, tmp: pathlib.Path) -> Image.Image:
    png = tmp / (svg.stem + ".png")
    page = tmp / (svg.stem + ".html")
    page.write_text(
        '<html><body style="margin:0;background:transparent">'
        f'<img src="{svg.resolve().as_uri()}" width="{RENDER}" height="{RENDER}"></body></html>',
        encoding="utf-8",
    )
    subprocess.run(
        [
            CHROME,
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--default-background-color=00000000",
            f"--window-size={RENDER},{RENDER}",
            f"--screenshot={png}",
            page.as_uri(),
        ],
        check=True,
        capture_output=True,
    )
    return Image.open(png).convert("RGBA")


def main() -> None:
    with tempfile.TemporaryDirectory() as t:
        tmp = pathlib.Path(t)
        big = render(ICON / "MonitorGobloon.svg", tmp)
        images = [big.resize((n, n), Image.LANCZOS) for n in SIZES]
        images[-1].save(ICON / "MonitorGobloon-256.png")
        images[SIZES.index(64)].save(ICON / "MonitorGobloon-64.png")
        images[-1].save(ICON / "MonitorGobloon.ico", sizes=[(n, n) for n in SIZES], append_images=images[:-1])
        site = pathlib.Path("site/img")
        site.mkdir(parents=True, exist_ok=True)
        shutil.copy(ICON / "MonitorGobloon.svg", site / "icon.svg")
        images[-1].save(site / "icon-256.png")
        for svg in sorted((ICON / "tray").glob("*.svg")):
            img = render(svg, tmp)
            for n in TRAY:
                img.resize((n, n), Image.LANCZOS).save(ICON / "tray" / f"{svg.stem}-{n}.png")
    print("icons rendered")


if __name__ == "__main__":
    main()
