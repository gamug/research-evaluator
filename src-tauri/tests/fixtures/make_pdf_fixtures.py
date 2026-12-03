"""Generates the PDF fixtures used by the parser tests.

Run from the repository root: python src-tauri/tests/fixtures/make_pdf_fixtures.py

Each file is a small, valid PDF 1.4 written by hand (Helvetica, one text line per `Tj`), so the
output is deterministic and needs no library. They were not produced by a word processor; real
papers lay text out in more ways than these do.
"""

from pathlib import Path

OUT = Path(__file__).resolve().parent


def esc(text):
    bs = chr(92)
    return text.replace(bs, bs + bs).replace("(", bs + "(").replace(")", bs + ")")


def build(pages, leading=8):
    """`pages` is a list of pages; a page is a list of (font_size, text) lines. `leading` is the gap
    added to the font size between lines; a small one (2) is how most real papers are set, and
    makes the extractor emit no blank lines."""
    objects = []  # index 0 is object 1

    def add(body):
        objects.append(body)
        return len(objects)

    catalog = add(None)
    pages_obj = add(None)
    font = add(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
    kids = []
    for lines in pages:
        ops = ["BT", "72 760 Td"]
        for size, text in lines:
            ops.append(f"/F1 {size} Tf")
            ops.append(f"({esc(text)}) Tj")
            ops.append(f"0 -{size + leading} Td")
        ops.append("ET")
        stream = "\n".join(ops).encode("cp1252")
        content = add(b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream")
        page = add(
            f"<< /Type /Page /Parent {pages_obj} 0 R /MediaBox [0 0 595 842] "
            f"/Resources << /Font << /F1 {font} 0 R >> >> /Contents {content} 0 R >>".encode()
        )
        kids.append(f"{page} 0 R")
    objects[catalog - 1] = f"<< /Type /Catalog /Pages {pages_obj} 0 R >>".encode()
    objects[pages_obj - 1] = (
        f"<< /Type /Pages /Kids [{' '.join(kids)}] /Count {len(kids)} >>".encode()
    )

    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for number, body in enumerate(objects, start=1):
        offsets.append(len(out))
        out += f"{number} 0 obj\n".encode() + body + b"\nendobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objects) + 1}\n".encode() + b"0000000000 65535 f \n"
    for offset in offsets:
        out += f"{offset:010d} 00000 n \n".encode()
    out += f"trailer\n<< /Size {len(objects) + 1} /Root {catalog} 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
    return bytes(out)


def write(name, pages):
    (OUT / name).write_bytes(build(pages))
    print("wrote", name)


T, H, B = 18, 14, 11

write(
    "thesis_en.pdf",
    [
        [
            (T, "Effects of Sleep on Memory"),
            (B, "Abstract"),
            (B, "This study measures how sleep changes recall in adults."),
            (H, "1. Introduction"),
            (B, "Sleep supports memory (Walker, 2017). Earlier work agrees [1]."),
            (B, "We ask whether short naps help as much as a full night."),
            (H, "2. Methodology"),
            (B, "Forty adults took part in a two-week study."),
            (B, "Table 1: Study groups."),
        ],
        [
            (H, "3. Results"),
            (B, "Recall improved by 12 percent after a night of sleep [2, 3]."),
            (B, "Figure 1: Change in recall."),
            (H, "4. Conclusions"),
            (B, "Sleep helps memory, and naps help a little."),
            (H, "References"),
            (B, "[1] Walker, M. (2017). Why We Sleep."),
            (B, "[2] Lee, K. (2018). Naps and recall."),
            (B, "[3] Smith, J. (2019). Memory and rest."),
        ],
    ],
)

write(
    "tesis_es.pdf",
    [
        [
            (T, "Efectos del sueno en la memoria"),
            (H, "1. Introducción"),
            (B, "El sueño favorece la memoria (García, 2021)."),
            (H, "2. Metodología"),
            (B, "Participaron cuarenta adultos."),
            (H, "3. Resultados"),
            (B, "La memoria mejoró un 12 por ciento."),
            (H, "4. Conclusiones"),
            (B, "El sueño ayuda a la memoria."),
            (H, "Referencias"),
            (B, "García, A. (2021). El sueño y la memoria."),
        ]
    ],
)

write(
    "unheaded.pdf",
    [
        [
            (B, "Notes from a meeting about the project schedule."),
            (B, "We agreed to meet again next week and review the open items."),
            (B, "Nobody wrote a heading anywhere in this file."),
        ]
    ],
)

# Tightly spaced lines, as in most real papers: no blank lines come out of the extractor.
write_tight = build(
    [
        [
            (H, "1. Introduction"),
            (B, "Sleep supports memory (Walker, 2017)."),
            (H, "2. Methodology"),
            (B, "1. Open the settings window"),
            (B, "3. Participants were recruited from"),
            (B, "the local university and signed up."),
            (H, "References"),
            (B, "Lee, K. (2018). Naps and recall. Journal of Sleep, 4(2), 1-9."),
            (B, "Smith, J. (2019). Memory and rest. Sleep Review, 7, 22-30."),
            (B, "Wu, T. (2020). Dreams and the way they are kept in the long"),
            (B, "term. Brain, 3, 5-8."),
            (B, "12"),
            (B, "Jones, A. (2017). More work. Mind, 1, 1-2."),
        ]
    ],
    leading=2,
)
(OUT / "tight_layout.pdf").write_bytes(write_tight)
print("wrote tight_layout.pdf")

# Numbered subsections stay inside their section.
write(
    "subsections.pdf",
    [
        [
            (H, "1. Introduction"),
            (B, "Opening words."),
            (H, "1.1 Background"),
            (B, "Earlier work."),
            (H, "2. Methodology"),
            (H, "2.1 Participants"),
            (B, "Forty adults."),
        ]
    ],
)

# Not a PDF at all, and a PDF with a damaged body.
(OUT / "not_a_pdf.pdf").write_bytes(b"This is plain text, not a PDF.\n")
(OUT / "truncated.pdf").write_bytes(build([[(B, "Cut short.")]])[:120])
print("wrote not_a_pdf.pdf, truncated.pdf")

# A scanned paper has pages but no text layer, and an encrypted one names an /Encrypt dictionary
# in its trailer.
(OUT / "scanned.pdf").write_bytes(build([[(B, "")], [(B, "")]]))
(OUT / "encrypted.pdf").write_bytes(
    build([[(B, "Secret.")]]).replace(b"/Root 1 0 R", b"/Root 1 0 R /Encrypt 99 0 R")
)
print("wrote scanned.pdf, encrypted.pdf")

# A readable paper that only talks about the /Encrypt entry must not look encrypted.
write("mentions_encrypt.pdf", [[(14, "1. Introduction"), (11, "The /Encrypt entry marks a protected PDF.")]])
