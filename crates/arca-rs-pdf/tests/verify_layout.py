"""Optional in-memory check of the local Rust example. Never opens a URL."""

import base64
import json
from pathlib import Path
import subprocess
import sys

import pymupdf
from PIL import Image
import zxingcpp


# Public QR specification example. Keep test graphics out of version control.
EXPECTED = {
    "ver": 1, "fecha": "2020-10-13", "cuit": 30000000007, "ptoVta": 10,
    "tipoCmp": 1, "nroCmp": 94, "importe": 12100, "moneda": "DOL", "ctz": 65,
    "tipoDocRec": 80, "nroDocRec": 20000000001, "tipoCodAut": "E",
    "codAut": 70417054367476,
}
PREFIX = "https://www.arca.gob.ar/fe/qr/?p="
LABELS = ("ORIGINAL", "DUPLICADO", "TRIPLICADO")


def verify(binary, paper, width_mm, long):
    args = [binary, paper]
    if long:
        args.append("long")
    data = subprocess.check_output(args)
    labels = LABELS if long else LABELS[:2]
    with pymupdf.open(stream=data, filetype="pdf") as pdf:
        assert len(pdf) % len(labels) == 0
        pages = len(pdf) // len(labels)
        assert (pages > 1 if long else pages == 1), "run cargo test to rebuild the example"
        for i, page in enumerate(pdf):
            assert abs(page.rect.width / 72 * 25.4 - width_mm) < 0.005
            assert not page.get_links()
            text = page.get_text()
            assert labels[i // pages] in text
            assert f"Hoja {i % pages + 1} / {pages}" in text
            words = [pymupdf.Rect(word[:4]) for word in page.get_text("words")]
            assert all(page.rect.contains(word) for word in words)
            fonts = {font[3] for font in page.get_fonts()}
            expected_fonts = {"Courier", "Courier-Bold"}
            if paper == "a4":
                expected_fonts.update({"Helvetica", "Helvetica-Bold"})
            assert fonts == expected_fonts
            assert all(font[1] == "n/a" for font in page.get_fonts())
            if i % pages == 0:
                assert "EJEMPLO SIN VALIDEZ" in text
            if i % pages != pages - 1:
                assert not page.get_images()
                continue
            assert "12100.00" in text
            (image_info,) = page.get_image_info()
            bounds = pymupdf.Rect(image_info["bbox"])
            assert image_info["bpc"] == 1
            assert page.rect.contains(bounds)
            assert not any(bounds.intersects(word) for word in words)
            for dpi in (203, 300):
                raster = page.get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY, alpha=False)
                image = Image.frombytes("L", (raster.width, raster.height), raster.samples)
                codes = zxingcpp.read_barcodes(image)
                assert len(codes) == 1, (paper, i, dpi)
                qr = page.get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY, clip=bounds)
                assert set(qr.samples) == {0, 255}, (paper, i, dpi)
                code = codes[0].text
                assert code.startswith(PREFIX)
                assert json.loads(base64.b64decode(code[len(PREFIX):], validate=True)) == EXPECTED
        if long:
            for copy in range(len(labels)):
                text = "".join(pdf[copy * pages + j].get_text() for j in range(pages))
                assert text.count("-15.00") == 1
        print(paper, len(labels), "copies,", len(pdf), "pages,", len(data), "bytes")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run Python without -O so checks are enabled")
    example = Path(sys.argv[1]).resolve(strict=True)
    for medium, width in (("58", 58), ("80", 80), ("a4", 210)):
        for extended in (False, True):
            verify(example, medium, width, extended)
