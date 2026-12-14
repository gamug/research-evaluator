"""Generates the DOCX fixtures used by the parser tests.

Run from the repository root: python src-tauri/tests/fixtures/make_docx_fixtures.py

The files are minimal but structurally valid Office Open XML packages. They were not opened in
Microsoft Word; they exist to exercise the parser's reading of document.xml, styles.xml and
docProps/app.xml. The output is deterministic, so regenerating produces identical bytes.
"""

import zipfile
from pathlib import Path
from xml.sax.saxutils import escape

OUT = Path(__file__).resolve().parent

W = (
    'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" '
    'xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" '
    'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" '
    'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
    'xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" '
    'xmlns:v="urn:schemas-microsoft-com:vml"'
)

CONTENT_TYPES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
<Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>"""

RELS = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"""


def app_xml(pages):
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">'
        f"<Pages>{pages}</Pages></Properties>"
    )


def styles_xml(heading_ids):
    """English names for the style ids; Word stores 'heading N' even in a localized UI."""
    parts = [f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:styles {W}>']
    parts.append('<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>')
    parts.append('<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/></w:style>')
    for level, style_id in enumerate(heading_ids, start=1):
        parts.append(
            f'<w:style w:type="paragraph" w:styleId="{style_id}"><w:name w:val="heading {level}"/>'
            f"<w:pPr><w:outlineLvl w:val=\"{level - 1}\"/></w:pPr></w:style>"
        )
    parts.append("</w:styles>")
    return "".join(parts)


def para(text, style=None, outline=None):
    ppr = ""
    if style or outline is not None:
        ppr = "<w:pPr>"
        if style:
            ppr += f'<w:pStyle w:val="{style}"/>'
        if outline is not None:
            ppr += f'<w:outlineLvl w:val="{outline}"/>'
        ppr += "</w:pPr>"
    return f"<w:p>{ppr}<w:r><w:t xml:space=\"preserve\">{escape(text)}</w:t></w:r></w:p>"


def table():
    cell = lambda t: f"<w:tc><w:p><w:r><w:t>{t}</w:t></w:r></w:p></w:tc>"
    return (
        "<w:tbl><w:tr>" + cell("Group") + cell("Mean") + "</w:tr><w:tr>"
        + cell("A") + cell("3.2") + "</w:tr></w:tbl>"
    )


def figure():
    """One picture, as Word writes it."""
    return (
        "<w:p><w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic/></a:graphicData>"
        "</a:graphic></wp:inline></w:drawing></w:r></w:p>"
    )


def figure_with_fallback():
    """One picture written as mc:AlternateContent: a drawing in Choice and a pict in Fallback."""
    return (
        "<w:p><w:r><mc:AlternateContent><mc:Choice Requires=\"wps\"><w:drawing><wp:inline><a:graphic>"
        "<a:graphicData><pic:pic/></a:graphicData></a:graphic></wp:inline></w:drawing></mc:Choice>"
        "<mc:Fallback><w:pict><v:shape><v:imagedata/></v:shape></w:pict></mc:Fallback>"
        "</mc:AlternateContent></w:r></w:p>"
    )


def heading_with_text_box(text, style, box_text):
    """A heading paragraph that also holds a text box, which contains a nested paragraph."""
    return (
        f'<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr><w:r><w:t>{escape(text)}</w:t></w:r>'
        "<w:r><w:drawing><wp:anchor><a:graphic><a:graphicData><w:txbxContent>"
        f"<w:p><w:r><w:t>{escape(box_text)}</w:t></w:r></w:p>"
        "</w:txbxContent></a:graphicData></a:graphic></wp:anchor></w:drawing></w:r></w:p>"
    )


def document_xml(body):
    return f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document {W}><w:body>{body}</w:body></w:document>'


def write(name, parts):
    path = OUT / name
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for part_name, data in parts.items():
            info = zipfile.ZipInfo(part_name, date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)
    print("wrote", path.name)


def package(body, pages, heading_ids=("Heading1", "Heading2", "Heading3")):
    return {
        "[Content_Types].xml": CONTENT_TYPES,
        "_rels/.rels": RELS,
        "word/document.xml": document_xml(body),
        "word/styles.xml": styles_xml(heading_ids),
        "docProps/app.xml": app_xml(pages),
    }


# English thesis with numbered headings, a subsection, a table, a figure and references.
english = "".join(
    [
        para("A Study of Things", "Title"),
        para("This abstract is not a section."),
        para("1. Introduction", "Heading1"),
        para("Prior work [1] and (Smith, 2020) motivate the problem."),
        para("The problem is that things are unmeasured [2, 3]."),
        para("2. Objectives", "Heading1"),
        para("To measure things."),
        para("3. Literature Review", "Heading1"),
        para("Many authors wrote about things."),
        para("3.1 Prior Work", "Heading2"),
        para("Jones et al., 2019 measured some things."),
        para("4. Methodology", "Heading1"),
        para("We measured things in a table."),
        table(),
        figure(),
        para("5. Results", "Heading1"),
        para("Things were measured."),
        para("6. Conclusions", "Heading1"),
        para("Things can be measured."),
        para("References", "Heading1"),
        para("Smith, J. (2020). Things. Journal of Things."),
        para("Jones, A. et al. (2019). More things. Journal of Things."),
        para("Lee, K. (2018). Even more things. Journal of Things."),
    ]
)
write("thesis_en.docx", package(english, 7))

# Spanish thesis: localized style ids (the names inside styles.xml stay 'heading N') and
# accents written as a letter plus a combining mark, as Word and macOS produce them.
spanish = "".join(
    [
        para("Un estudio de cosas", "Title"),
        para("Planteamiento del problema", "Ttulo1"),
        para("Las cosas no se miden (García, 2021)."),
        para("Objetivos", "Ttulo1"),
        para("Medir las cosas."),
        para("Marco teórico", "Ttulo1"),
        para("Muchos autores escribieron sobre cosas [4]."),
        para("Metodología", "Ttulo1"),
        para("Se midieron cosas."),
        para("Resultados", "Ttulo1"),
        para("Las cosas fueron medidas."),
        para("Conclusiones", "Ttulo1"),
        para("Las cosas se pueden medir."),
        para("Referencias", "Ttulo1"),
        para("García, M. (2021). Cosas. Revista de Cosas."),
    ]
)
write("tesis_es.docx", package(spanish, 5, heading_ids=("Ttulo1", "Ttulo2", "Ttulo3")))

# No heading styles at all: even bold-looking "Introduction" is just a paragraph.
plain = "".join(
    [
        para("Introduction"),
        para("This document has no heading styles."),
        para("Methodology"),
        para("Only normal paragraphs."),
    ]
)
write("no_headings.docx", package(plain, 1))

# Headings marked only by an outline level, with no style: the parser must still find them.
outline_only = "".join(
    [
        para("Introduction", outline=0),
        para("Outline levels mark this heading."),
        para("Results", outline=0),
        para("And this one."),
    ]
)
parts = package(outline_only, 2)
parts["word/styles.xml"] = styles_xml(("Heading1",))
write("outline_headings.docx", parts)

# A valid zip that is not a DOCX (no word/document.xml).
write("not_a_docx.docx", {"hello.txt": "this is just a zip"})

# Not even a zip.
(OUT / "plain_text.docx").write_text("this is not a zip file\n", encoding="utf-8")
print("wrote plain_text.docx")

# Word-style shapes: a heading holding a text box, a picture with a fallback, and a reference
# list under a plain (unstyled) "References" paragraph.
shapes = "".join(
    [
        heading_with_text_box("1. Introduction", "Heading1", "Boxed note"),
        para("Body text."),
        figure_with_fallback(),
        para("References"),
        para("Smith, J. (2020). Things (Smith, 2020)."),
        para("Lee, K. (2018). More things."),
    ]
)
write("word_shapes.docx", package(shapes, 3))

# An old binary .doc (or a password-protected .docx) is an OLE file, not a zip.
(OUT / "legacy_ole.docx").write_bytes(bytes.fromhex("D0CF11E0A1B11AE1") + b"\x00" * 64)
print("wrote legacy_ole.docx")

# A thesis whose literature review sits one level below a chapter heading the parser does not
# know ("MARCO REFERENCIAL"), as found in a real document, and whose problem statement comes in
# two sections ("INTRODUCCIÓN" and "PLANTEAMIENTO DEL PROBLEMA"). Generic text only.
nested = "".join(
    [
        para("INTRODUCCIÓN", "Heading1"),
        para("Texto de la introducción."),
        para("PLANTEAMIENTO DEL PROBLEMA", "Heading1"),
        para("Texto del planteamiento del problema."),
        para("OBJETIVOS", "Heading1"),
        para("Texto de los objetivos."),
        para("MARCO REFERENCIAL", "Heading1"),
        para("MARCO CONCEPTUAL", "Heading2"),
        para("Texto del marco conceptual."),
        para("Un concepto clave", "Heading3"),
        para("Texto del concepto."),
        para("ESTADO DEL ARTE", "Heading2"),
        para("Texto del estado del arte."),
        para("METODOLOGÍA", "Heading1"),
        para("Texto de la metodología."),
        para("RESULTADOS", "Heading1"),
        para("Texto de los resultados."),
        para("CONCLUSIONES", "Heading1"),
        para("Texto de las conclusiones."),
    ]
)
write("nested_known_headings.docx", package(nested, 10))

# A proposal typed with no heading styles at all, as a real one was: the headings are ordinary
# paragraphs. Generic text only.
unstyled = "".join(
    [
        para("Propuesta"),
        para("Planteamiento del problema"),
        para("-Dificultad para probar soluciones."),
        para("Objetivo general"),
        para("Medir las cosas."),
        para("Los resultados se miden al final del proyecto."),
        para("Metolodologia"),
        para("Se medirán cosas."),
        para("Referencias"),
        para("García, M. (2021). Cosas. Revista de Cosas."),
    ]
)
write("unstyled_es.docx", package(unstyled, 2))

# One styled heading is enough to trust the styles: the plain "Methodology" stays text.
mixed = "".join(
    [
        para("Introduction", "Heading1"),
        para("Methodology"),
        para("Still the introduction."),
    ]
)
write("mixed_headings.docx", package(mixed, 1))

# No heading styles and no heading names: nothing to make a section of.
prose = "".join(
    [
        para("A note about things"),
        para("This document is plain prose and names no section."),
    ]
)
write("plain_prose.docx", package(prose, 1))

# A typed table of contents, with the page after each entry, before the real headings.
contents = "".join(
    [
        para("Introducción 1"),
        para("Metodología 4"),
        para("Resultados.......... 9"),
        para("Introducción"),
        para("Texto de la introducción."),
        para("Metodología"),
        para("Texto de la metodología."),
    ]
)
write("unstyled_contents.docx", package(contents, 2))

# A numbered list typed by hand under a heading that is not numbered.
typed_list = "".join(
    [
        para("Metodología"),
        para("El trabajo tiene dos fases"),
        para("1. Convocatoria"),
        para("2. Prototipado"),
    ]
)
write("unstyled_list.docx", package(typed_list, 1))

# Headings numbered by hand: a numbered title with no known name ends the section before it.
typed_numbers = "".join(
    [
        para("1. Introducción"),
        para("Texto de la introducción."),
        para("2. Presupuesto"),
        para("Texto del presupuesto."),
    ]
)
write("unstyled_numbered.docx", package(typed_numbers, 1))
