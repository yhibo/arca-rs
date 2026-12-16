"""Check the local Rust example and/or the three CLI samples without opening URLs."""

import argparse
import base64
import json
from pathlib import Path
import subprocess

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
MEDIA = (("58", 58), ("80", 80), ("a4", 210))


def verify_qr(page, words, paper, i):
    # Decode the entire printed page at two printer resolutions. Reading only
    # an embedded image would miss a displaced, shrunken or obscured QR.
    (image_info,) = page.get_image_info()
    bounds = pymupdf.Rect(image_info["bbox"])
    assert image_info["bpc"] == 1
    assert image_info["width"] == image_info["height"]
    assert abs(bounds.width - bounds.height) < 0.01
    assert page.rect.contains(bounds)
    assert not any(bounds.intersects(word) for word in words)
    for dpi in (203, 300):
        raster = page.get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY, alpha=False)
        image = Image.frombytes("L", (raster.width, raster.height), raster.samples)
        codes = zxingcpp.read_barcodes(image)
        assert len(codes) == 1, (paper, i, dpi)
        qr = page.get_pixmap(dpi=dpi, colorspace=pymupdf.csGRAY, clip=bounds)
        assert set(qr.samples) == {0, 255}, (paper, i, dpi)
        assert codes[0].format == zxingcpp.BarcodeFormat.QRCode
        code = codes[0].text
        assert code.startswith(PREFIX)
        assert json.loads(base64.b64decode(code[len(PREFIX):], validate=True)) == EXPECTED
    return bounds


def verify_sample(folder, paper, width_mm):
    path = folder / f"sample-{paper}.pdf"
    with pymupdf.open(path) as pdf:
        assert len(pdf) == 1, path
        page = pdf[0]
        assert abs(page.rect.width / 72 * 25.4 - width_mm) < 0.005, path
        height_mm = page.rect.height / 72 * 25.4
        if paper == "a4":
            assert abs(height_mm - 297) < 0.005, path
        else:
            assert width_mm < height_mm <= 600.005, path
        assert not page.get_links(), path
        # An infinite clip includes any words that fell outside the media box.
        words = [
            pymupdf.Rect(word[:4])
            for word in page.get_text("words", clip=pymupdf.INFINITE_RECT())
        ]
        assert words and all(page.rect.contains(word) for word in words), path
        bounds = verify_qr(page, words, paper, 0)
        assert bounds.width / 72 * 25.4 >= 30, path
        warnings = page.search_for("SIN VALIDEZ FISCAL")
        assert any(box.y1 < page.rect.height / 4 for box in warnings), path
        assert any(box.y0 > page.rect.height * 3 / 4 for box in warnings), path
        text = " ".join(page.get_text().split())
        assert not any(label in text for label in LABELS), path
        for token in (
            "EJEMPLO", "FACTURA", "Imprenta del Sur", "Estudio Horizonte",
            "30-00000000-7", "20-00000000-1", "00010", "00000094", "13/10/2020",
            "Catálogos", "Carpetas", "Cajas", "6.000,00", "2.500,00", "1.500,00",
            "10.000,00", "IVA 21%", "2.100,00", "USD", "12.100,00", "786.500,00",
            "CAE", str(EXPECTED["codAut"]), "23/10/2020",
        ):
            assert token in text, (path, token)
        print(path.name, "203 and 300 dpi,", path.stat().st_size, "bytes")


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
            verify_qr(page, words, paper, i)
        if long:
            for copy in range(len(labels)):
                text = "".join(pdf[copy * pages + j].get_text() for j in range(pages))
                assert text.count("-15.00") == 1
        print(paper, len(labels), "copies,", len(pdf), "pages,", len(data), "bytes")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run Python without -O so checks are enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("example", nargs="?", type=Path, help="compiled receipt example")
    parser.add_argument(
        "--samples", type=Path, metavar="FOLDER",
        help="folder with sample-a4.pdf, sample-80.pdf and sample-58.pdf from arca invoice sample",
    )
    args = parser.parse_args()
    if not (args.example or args.samples):
        parser.error("supply the example binary, --samples FOLDER, or both")
    if args.example:
        example = args.example.resolve(strict=True)
        for medium, width in MEDIA:
            for extended in (False, True):
                verify(example, medium, width, extended)
    if args.samples:
        folder = args.samples.resolve(strict=True)
        for medium, width in MEDIA:
            verify_sample(folder, medium, width)
