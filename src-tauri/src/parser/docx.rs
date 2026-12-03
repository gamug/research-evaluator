//! Reads a Word (.docx) file: heading styles from the document XML become sections, and the
//! metrics are computed locally. Nothing here calls the language model.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use zip::ZipArchive;

use super::metrics::count_citations;
use super::model::{classify_heading, is_references_heading, Document, FileKind, Section};
use super::ParseError;

/// The largest part of the package that is read, so a crafted file cannot exhaust memory.
const MAX_PART_BYTES: u64 = 64 * 1024 * 1024;

/// The first bytes of an OLE container: an old .doc file, or a password-protected .docx.
const OLE_SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// Parses the Word document at `path` into the document model.
pub fn parse_docx(path: &Path) -> Result<Document, ParseError> {
    let mut file = File::open(path)
        .map_err(|error| ParseError::Unreadable(format!("{}: {error}", path.display())))?;
    let mut signature = [0u8; 8];
    if file.read_exact(&mut signature).is_ok() && signature == OLE_SIGNATURE {
        return Err(ParseError::LegacyOrProtected);
    }
    file.rewind()
        .map_err(|error| ParseError::Unreadable(format!("{}: {error}", path.display())))?;
    let mut package = ZipArchive::new(file).map_err(|_| ParseError::NotADocx)?;

    let document_xml = read_part(&mut package, "word/document.xml")?.ok_or(ParseError::NotADocx)?;
    let styles = match read_part(&mut package, "word/styles.xml")? {
        Some(xml) => parse_styles(&xml)?,
        None => HashMap::new(),
    };
    let pages = match read_part(&mut package, "docProps/app.xml")? {
        Some(xml) => parse_pages(&xml),
        None => None,
    };

    let body = parse_body(&document_xml, &styles)?;
    let mut document = assemble(body.blocks);
    document.tables = body.tables;
    document.figures = body.figures;
    document.pages = pages;
    Ok(document)
}

/// Reads one part of the package, or `None` when it is not there.
fn read_part(package: &mut ZipArchive<File>, name: &str) -> Result<Option<Vec<u8>>, ParseError> {
    let Ok(entry) = package.by_name(name) else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    entry
        .take(MAX_PART_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| ParseError::Malformed(format!("{name}: {error}")))?;
    if bytes.len() as u64 > MAX_PART_BYTES {
        return Err(ParseError::Malformed(format!("{name} is too large")));
    }
    Ok(Some(bytes))
}

/// A paragraph of the body, outside tables.
enum Block {
    /// A heading with its level (1 is the highest) and text.
    Heading(u8, String),
    Paragraph(String),
}

struct Body {
    blocks: Vec<Block>,
    tables: usize,
    figures: usize,
}

/// Text boxes hold their own paragraphs, and `mc:Fallback` repeats what `mc:Choice` already says.
fn is_skipped(start: &BytesStart<'_>) -> bool {
    matches!(local_name(start).as_str(), "txbxContent" | "Fallback")
}

fn local_name(start: &BytesStart<'_>) -> String {
    start.local_name().as_ref().to_owned()
}

/// The value of the attribute whose local name is `name`.
fn attribute(start: &BytesStart<'_>, name: &str) -> Option<String> {
    start
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.local_name().as_ref() == name)
        .and_then(|attribute| attribute.normalized_value(XmlVersion::Explicit1_0).ok())
        .map(|value| value.into_owned())
}

/// Maps style ids to heading levels, from the style name (`heading 2`, which Word keeps in
/// English in every UI language) or the style's outline level.
fn parse_styles(xml: &[u8]) -> Result<HashMap<String, u8>, ParseError> {
    let mut reader = Reader::from_reader(xml);
    let mut levels = HashMap::new();
    let mut current: Option<(String, Option<u8>)> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) | Ok(Event::Empty(start)) => {
                match local_name(&start).as_str() {
                    "style" => {
                        let id = attribute(&start, "styleId").unwrap_or_default();
                        current = Some((id, None));
                    }
                    "name" => {
                        if let (Some((_, level)), Some(value)) =
                            (&mut current, attribute(&start, "val"))
                        {
                            *level = level.or(level_from_name(&value));
                        }
                    }
                    "outlineLvl" => {
                        if let (Some((_, level)), Some(value)) =
                            (&mut current, attribute(&start, "val"))
                        {
                            let outline =
                                value.parse::<u8>().ok().filter(|v| *v <= 8).map(|v| v + 1);
                            *level = level.or(outline);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(end)) if end.local_name().as_ref() == "style" => {
                if let Some((id, Some(level))) = current.take() {
                    levels.insert(id, level);
                }
                current = None;
            }
            Ok(Event::Eof) => break,
            Err(error) => return Err(ParseError::Malformed(format!("word/styles.xml: {error}"))),
            _ => {}
        }
    }
    Ok(levels)
}

/// `heading 2` or `Heading 2` gives 2.
fn level_from_name(name: &str) -> Option<u8> {
    let lower = name.trim().to_lowercase();
    lower
        .strip_prefix("heading ")
        .and_then(|digits| digits.trim().parse::<u8>().ok())
        .filter(|level| (1..=9).contains(level))
}

/// A heading level from a style id when `styles.xml` does not define it: `Heading2`, `Ttulo2`.
fn level_from_style_id(id: &str) -> Option<u8> {
    let lower = id.to_lowercase();
    let digits = ["heading", "ttulo", "titulo"]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))?;
    digits
        .parse::<u8>()
        .ok()
        .filter(|level| (1..=9).contains(level))
}

fn parse_pages(xml: &[u8]) -> Option<usize> {
    let mut reader = Reader::from_reader(xml);
    let mut in_pages = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => in_pages = start.local_name().as_ref() == "Pages",
            Ok(Event::Text(text)) if in_pages => {
                return text.xml10_content().trim().parse::<usize>().ok();
            }
            Ok(Event::End(_)) => in_pages = false,
            Ok(Event::Eof) | Err(_) => return None,
            _ => {}
        }
    }
}

/// Reads the body paragraphs, skipping the text of tables (which are only counted).
fn parse_body(xml: &[u8], styles: &HashMap<String, u8>) -> Result<Body, ParseError> {
    let mut reader = Reader::from_reader(xml);
    let mut body = Body {
        blocks: Vec::new(),
        tables: 0,
        figures: 0,
    };
    let mut table_depth = 0usize;
    // Depth inside a text box or an `mc:Fallback`, whose content is not part of the body text.
    let mut skip_depth = 0usize;
    let mut in_paragraph = false;
    let mut in_text = false;
    let mut text = String::new();
    let mut style_id: Option<String> = None;
    let mut outline: Option<u8> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) if skip_depth > 0 => {
                if is_skipped(&start) {
                    skip_depth += 1;
                }
            }
            Ok(Event::End(end)) if skip_depth > 0 => {
                if matches!(end.local_name().as_ref(), "txbxContent" | "Fallback") {
                    skip_depth -= 1;
                }
            }
            Ok(Event::Start(start)) if is_skipped(&start) => skip_depth += 1,
            Ok(Event::Empty(_)) | Ok(Event::Text(_)) | Ok(Event::GeneralRef(_))
                if skip_depth > 0 => {}
            Ok(Event::Start(start)) => match local_name(&start).as_str() {
                "tbl" => {
                    if table_depth == 0 {
                        body.tables += 1;
                    }
                    table_depth += 1;
                }
                "p" if table_depth == 0 => {
                    in_paragraph = true;
                    text.clear();
                    style_id = None;
                    outline = None;
                }
                "t" => in_text = true,
                "pic" | "imagedata" => body.figures += 1,
                _ => {}
            },
            Ok(Event::Empty(start)) => match local_name(&start).as_str() {
                "pStyle" if in_paragraph => style_id = attribute(&start, "val"),
                "outlineLvl" if in_paragraph => {
                    outline = attribute(&start, "val")
                        .and_then(|value| value.parse::<u8>().ok())
                        .filter(|value| *value <= 8)
                        .map(|value| value + 1);
                }
                "tab" | "br" if in_paragraph => text.push(' '),
                "pic" | "imagedata" => body.figures += 1,
                _ => {}
            },
            Ok(Event::Text(content)) if in_paragraph && in_text => {
                text.push_str(&content.xml10_content());
            }
            Ok(Event::GeneralRef(reference)) if in_paragraph && in_text => {
                if let Ok(Some(character)) = reference.resolve_char_ref() {
                    text.push(character);
                } else {
                    match reference.xml10_content().as_ref() {
                        "amp" => text.push('&'),
                        "lt" => text.push('<'),
                        "gt" => text.push('>'),
                        "quot" => text.push('"'),
                        "apos" => text.push('\''),
                        _ => {}
                    }
                }
            }
            Ok(Event::End(end)) => match end.local_name().as_ref() {
                "t" => in_text = false,
                "tbl" => table_depth = table_depth.saturating_sub(1),
                "p" if in_paragraph => {
                    in_paragraph = false;
                    let paragraph = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !paragraph.is_empty() {
                        let level = style_id
                            .as_deref()
                            .and_then(|id| {
                                styles.get(id).copied().or_else(|| level_from_style_id(id))
                            })
                            .or(outline);
                        body.blocks.push(match level {
                            Some(level) => Block::Heading(level, paragraph),
                            None => Block::Paragraph(paragraph),
                        });
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(ParseError::Malformed(format!("word/document.xml: {error}")));
            }
            _ => {}
        }
    }
    Ok(body)
}

/// Builds the sections, the paragraphs and the text metrics from the body blocks.
///
/// A heading starts a section when its level is at most the section level, which is the highest
/// (smallest) level among the headings that name a known section, or among all headings when none
/// does. A deeper heading stays inside the current section as a line of its text.
fn assemble(blocks: Vec<Block>) -> Document {
    let headings = blocks.iter().filter_map(|block| match block {
        Block::Heading(level, title) => Some((*level, title.as_str())),
        Block::Paragraph(_) => None,
    });
    let known = headings
        .clone()
        .filter(|(_, title)| classify_heading(title) != super::model::SectionKind::Other)
        .map(|(level, _)| level)
        .min();
    let section_level = known.or_else(|| headings.map(|(level, _)| level).min());

    let mut document = Document::new(FileKind::Docx);
    let mut in_references = false;
    for block in blocks {
        match block {
            Block::Heading(level, title) if Some(level) <= section_level => {
                in_references = is_references_heading(&title);
                document.sections.push(Section {
                    kind: classify_heading(&title),
                    title,
                    text: String::new(),
                });
            }
            Block::Heading(_, title) => {
                if let Some(section) = document.sections.last_mut() {
                    push_line(&mut section.text, &title);
                }
            }
            Block::Paragraph(paragraph) => {
                if is_references_heading(&paragraph) {
                    // an unstyled "References" line still opens the reference list
                    in_references = true;
                } else if in_references {
                    document.references += 1;
                } else {
                    document.citations += count_citations(&paragraph);
                }
                if let Some(section) = document.sections.last_mut() {
                    push_line(&mut section.text, &paragraph);
                }
                document.paragraphs.push(paragraph);
            }
        }
    }
    document
}

fn push_line(text: &mut String, line: &str) {
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(line);
}
