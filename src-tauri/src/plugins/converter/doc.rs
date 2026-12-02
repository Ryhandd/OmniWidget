//! Konversi dokumen tanpa Pandoc.
//!
//! Pipeline: DOCX -> blok -> (Markdown | HTML | teks), dan Markdown/HTML -> blok -> DOCX.
//! Markdown ke HTML memakai `pulldown-cmark`; HTML dibaca dengan `scraper` (MIT);
//! DOCX ditulis dengan `docx-rs` dan dibaca manual dari `word/document.xml`.

use super::{error::ConvError, formats::Format, CancelToken};
use ego_tree::NodeRef;
use scraper::{Html, Node};
use std::{collections::HashMap, io::Read, path::Path, process::Command, sync::atomic::Ordering};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Block {
    Heading(u8, String),
    Paragraph(String),
    Quote(String),
    Code(String),
    List { ordered: bool, items: Vec<String> },
    Table(Vec<Vec<String>>),
}

pub fn convert(
    input: &Path,
    output: &Path,
    from: Format,
    to: Format,
    cancel: &CancelToken,
    progress: &dyn Fn(f32),
) -> Result<(), ConvError> {
    check(cancel)?;
    let blocks = match from {
        Format::Docx => read_docx(input)?,
        Format::Md => {
            let text = read_text(input)?;
            if to == Format::Html {
                progress(0.4);
                let html = markdown_to_html(&text);
                std::fs::write(output, html)?;
                progress(1.0);
                return Ok(());
            }
            parse_markdown(&text)
        }
        Format::Txt => {
            let text = read_text(input)?;
            // Teks polos tidak ditafsirkan sebagai Markdown: hanya dipecah menjadi paragraf.
            let blocks = parse_plain_text(&text);
            match to {
                Format::Html => {
                    std::fs::write(output, plain_blocks_to_html(&blocks))?;
                    progress(1.0);
                    return Ok(());
                }
                Format::Md => {
                    std::fs::write(output, plain_blocks_to_markdown(&blocks))?;
                    progress(1.0);
                    return Ok(());
                }
                _ => blocks,
            }
        }
        Format::Html => {
            let html = read_text(input)?;
            let md = html_to_markdown(&html);
            if to == Format::Md {
                std::fs::write(output, md)?;
                progress(1.0);
                return Ok(());
            }
            parse_markdown(&md)
        }
        _ => return Err(ConvError::NoRoute),
    };
    progress(0.4);
    check(cancel)?;

    match to {
        Format::Md => std::fs::write(output, blocks_to_markdown(&blocks))?,
        Format::Html => std::fs::write(output, markdown_to_html(&blocks_to_markdown(&blocks)))?,
        Format::Txt => std::fs::write(output, blocks_to_text(&blocks))?,
        Format::Docx => write_docx(&blocks, output)?,
        Format::Pdf => {
            let title = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Dokumen");
            write_pdf(&blocks, output, title)?
        }
        _ => return Err(ConvError::NoRoute),
    }
    progress(1.0);
    Ok(())
}

fn check(cancel: &CancelToken) -> Result<(), ConvError> {
    if cancel.load(Ordering::Relaxed) {
        Err(ConvError::Cancelled)
    } else {
        Ok(())
    }
}

fn read_text(path: &Path) -> Result<String, ConvError> {
    let mut text = String::new();
    std::fs::File::open(path)?.read_to_string(&mut text)?;
    Ok(text)
}

// ---------- Teks polos -> blok ----------

/// Paragraf dipisah baris kosong; baris dalam satu paragraf dipertahankan sebagai `\n`.
fn parse_plain_text(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() {
            if !para.is_empty() {
                blocks.push(Block::Paragraph(para.join("\n")));
                para.clear();
            }
        } else {
            para.push(line);
        }
    }
    if !para.is_empty() {
        blocks.push(Block::Paragraph(para.join("\n")));
    }
    blocks
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn plain_blocks_to_html(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        if let Block::Paragraph(t) = block {
            out.push_str("<p>");
            out.push_str(&escape_html(t).replace('\n', "<br>\n"));
            out.push_str("</p>\n");
        }
    }
    out
}

/// Escape karakter Markdown agar teks tampil apa adanya.
fn plain_blocks_to_markdown(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        if let Block::Paragraph(t) = block {
            for (n, line) in t.split('\n').enumerate() {
                if n > 0 {
                    // Hard break CommonMark: garis miring terbalik di akhir baris.
                    out.push_str("\\\n");
                }
                // Penanda blok di awal tiap baris (judul, daftar, daftar bernomor) juga di-escape.
                let digits = line.chars().take_while(char::is_ascii_digit).count();
                let marker = if line.starts_with(['#', '-', '+', '=']) {
                    Some(0)
                } else if digits > 0 && line[digits..].starts_with(['.', ')']) {
                    Some(digits)
                } else {
                    None
                };
                for (i, c) in line.char_indices() {
                    if Some(i) == marker
                        || matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '~' | '&')
                    {
                        out.push('\\');
                    }
                    out.push(c);
                }
            }
            out.push_str("\n\n");
        }
    }
    out
}

// ---------- Markdown -> HTML ----------

fn markdown_to_html(md: &str) -> String {
    use pulldown_cmark::{html, Options, Parser};
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(md, options);
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

// ---------- HTML -> Markdown ----------

fn html_to_markdown(html: &str) -> String {
    let document = Html::parse_document(html);
    let mut out = String::new();
    for child in document.tree.root().children() {
        walk_html(child, &mut out);
    }
    cleanup_markdown(out)
}

fn walk_html(node: NodeRef<Node>, out: &mut String) {
    match node.value() {
        Node::Text(text) => out.push_str(&collapse_ws(text)),
        Node::Element(element) => {
            let name = element.name();
            match name {
                "script" | "style" | "head" | "meta" | "link" | "noscript" | "svg" | "template" => {}
                "br" => out.push('\n'),
                "hr" => out.push_str("\n\n---\n\n"),
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    let level = name[1..].parse::<usize>().unwrap_or(1);
                    out.push_str("\n\n");
                    out.push_str(&"#".repeat(level));
                    out.push(' ');
                    walk_children(node, out);
                    out.push_str("\n\n");
                }
                "p" | "div" | "section" | "article" | "header" | "footer" | "main" | "body" | "table" | "tr" => {
                    out.push_str("\n\n");
                    walk_children(node, out);
                    out.push_str("\n\n");
                }
                "strong" | "b" => {
                    out.push_str("**");
                    walk_children(node, out);
                    out.push_str("**");
                }
                "em" | "i" => {
                    out.push('*');
                    walk_children(node, out);
                    out.push('*');
                }
                "code" => {
                    out.push('`');
                    walk_children(node, out);
                    out.push('`');
                }
                "pre" => {
                    out.push_str("\n\n```\n");
                    out.push_str(&collect_text(node));
                    out.push_str("\n```\n\n");
                }
                "blockquote" => {
                    let mut inner = String::new();
                    walk_children(node, &mut inner);
                    for line in inner.trim().lines() {
                        out.push_str("> ");
                        out.push_str(line);
                        out.push('\n');
                    }
                    out.push('\n');
                }
                "ul" | "ol" => {
                    out.push('\n');
                    walk_children(node, out);
                    out.push('\n');
                }
                "li" => {
                    out.push_str("\n- ");
                    walk_children(node, out);
                }
                "a" => {
                    let href = element.attr("href").unwrap_or("");
                    out.push('[');
                    walk_children(node, out);
                    out.push_str("](");
                    out.push_str(href);
                    out.push(')');
                }
                "img" => {
                    let alt = element.attr("alt").unwrap_or("");
                    let src = element.attr("src").unwrap_or("");
                    out.push_str("![");
                    out.push_str(alt);
                    out.push_str("](");
                    out.push_str(src);
                    out.push(')');
                }
                "td" | "th" => {
                    out.push_str(" | ");
                    walk_children(node, out);
                }
                _ => walk_children(node, out),
            }
        }
        _ => walk_children(node, out),
    }
}

fn walk_children(node: NodeRef<Node>, out: &mut String) {
    for child in node.children() {
        walk_html(child, out);
    }
}

fn collect_text(node: NodeRef<Node>) -> String {
    let mut out = String::new();
    match node.value() {
        Node::Text(text) => out.push_str(text),
        _ => {
            for child in node.children() {
                out.push_str(&collect_text(child));
            }
        }
    }
    out
}

fn collapse_ws(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            space = true;
        } else {
            if space && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            space = false;
            out.push(ch);
        }
    }
    out
}

fn cleanup_markdown(text: String) -> String {
    let mut lines: Vec<String> = text.lines().map(|l| l.trim_end().to_string()).collect();
    // Rapatkan baris kosong beruntun.
    let mut out = String::new();
    let mut blank = 0;
    for line in lines.drain(..) {
        if line.is_empty() {
            blank += 1;
            if blank > 2 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(&line);
        out.push('\n');
    }
    out.trim().to_string() + "\n"
}

// ---------- Markdown -> blok ----------

fn parse_markdown(md: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut code: Option<String> = None;
    let mut quote: Vec<String> = Vec::new();
    let mut list: Option<(bool, Vec<String>)> = None;

    let flush_paragraph = |paragraph: &mut Vec<String>, blocks: &mut Vec<Block>| {
        if !paragraph.is_empty() {
            blocks.push(Block::Paragraph(paragraph.join(" ")));
            paragraph.clear();
        }
    };
    let flush_quote = |quote: &mut Vec<String>, blocks: &mut Vec<Block>| {
        if !quote.is_empty() {
            blocks.push(Block::Quote(quote.join(" ")));
            quote.clear();
        }
    };
    let flush_list = |list: &mut Option<(bool, Vec<String>)>, blocks: &mut Vec<Block>| {
        if let Some((ordered, items)) = list.take() {
            if !items.is_empty() {
                blocks.push(Block::List { ordered, items });
            }
        }
    };

    for line in md.lines() {
        if let Some(fence) = code.as_mut() {
            if line.trim_start().starts_with("```") {
                blocks.push(Block::Code(code.take().unwrap_or_default()));
            } else {
                fence.push_str(line);
                fence.push('\n');
            }
            continue;
        }

        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_quote(&mut quote, &mut blocks);
            flush_list(&mut list, &mut blocks);
            code = Some(String::new());
            continue;
        }
        if trimmed.is_empty() {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_quote(&mut quote, &mut blocks);
            flush_list(&mut list, &mut blocks);
            continue;
        }

        if let Some((level, text)) = heading(trimmed) {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_quote(&mut quote, &mut blocks);
            flush_list(&mut list, &mut blocks);
            blocks.push(Block::Heading(level, strip_inline(text)));
            continue;
        }

        if trimmed.starts_with('>') {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_list(&mut list, &mut blocks);
            quote.push(strip_inline(trimmed.trim_start_matches('>').trim()));
            continue;
        }

        if let Some((ordered, item)) = list_item(trimmed) {
            flush_paragraph(&mut paragraph, &mut blocks);
            flush_quote(&mut quote, &mut blocks);
            match &mut list {
                Some((kind, items)) if *kind == ordered => items.push(strip_inline(item)),
                _ => {
                    flush_list(&mut list, &mut blocks);
                    list = Some((ordered, vec![strip_inline(item)]));
                }
            }
            continue;
        }

        flush_quote(&mut quote, &mut blocks);
        flush_list(&mut list, &mut blocks);
        paragraph.push(strip_inline(trimmed));
    }

    if let Some(text) = code {
        blocks.push(Block::Code(text));
    }
    flush_paragraph(&mut paragraph, &mut blocks);
    flush_quote(&mut quote, &mut blocks);
    flush_list(&mut list, &mut blocks);
    blocks
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        Some((hashes as u8, line[hashes..].trim()))
    } else {
        None
    }
}

fn list_item(line: &str) -> Option<(bool, &str)> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return Some((false, rest));
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some((true, rest));
        }
    }
    None
}

/// Buang penanda Markdown inline sederhana untuk output teks/DOCX.
fn strip_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '`' | '*' | '_' | '~' => i += 1,
            '!' if i + 1 < chars.len() && chars[i + 1] == '[' => i += 1,
            '[' => {
                // [teks](url) -> teks (url)
                if let Some(close) = find_char(&chars, i + 1, ']') {
                    let label: String = chars[i + 1..close].iter().collect();
                    out.push_str(&label);
                    if close + 1 < chars.len() && chars[close + 1] == '(' {
                        if let Some(end) = find_char(&chars, close + 2, ')') {
                            let url: String = chars[close + 2..end].iter().collect();
                            out.push_str(" (");
                            out.push_str(&url);
                            out.push(')');
                            i = end + 1;
                            continue;
                        }
                    }
                    i = close + 1;
                } else {
                    out.push('[');
                    i += 1;
                }
            }
            '\\' if i + 1 < chars.len() => {
                out.push(chars[i + 1]);
                i += 2;
            }
            ch => {
                out.push(ch);
                i += 1;
            }
        }
    }
    out
}

fn find_char(chars: &[char], from: usize, needle: char) -> Option<usize> {
    (from..chars.len()).find(|i| chars[*i] == needle)
}

// ---------- Blok -> format ----------

fn blocks_to_markdown(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        match block {
            Block::Heading(level, text) => {
                out.push_str(&"#".repeat(*level as usize));
                out.push(' ');
                out.push_str(text);
                out.push_str("\n\n");
            }
            Block::Paragraph(text) => {
                out.push_str(text);
                out.push_str("\n\n");
            }
            Block::Quote(text) => {
                for line in text.lines() {
                    out.push_str("> ");
                    out.push_str(line);
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Code(text) => {
                out.push_str("```\n");
                out.push_str(text.trim_end());
                out.push_str("\n```\n\n");
            }
            Block::List { ordered, items } => {
                for (i, item) in items.iter().enumerate() {
                    if *ordered {
                        out.push_str(&format!("{}. ", i + 1));
                    } else {
                        out.push_str("- ");
                    }
                    out.push_str(item);
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Table(rows) => {
                let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
                if cols == 0 {
                    continue;
                }
                let cell = |r: &Vec<String>, i: usize| {
                    r.get(i).map(|c| c.replace('\n', " ").replace('|', "\\|")).unwrap_or_default()
                };
                for (ri, row) in rows.iter().enumerate() {
                    out.push('|');
                    for i in 0..cols {
                        out.push(' ');
                        out.push_str(&cell(row, i));
                        out.push_str(" |");
                    }
                    out.push('\n');
                    if ri == 0 {
                        out.push('|');
                        for _ in 0..cols {
                            out.push_str(" --- |");
                        }
                        out.push('\n');
                    }
                }
                out.push('\n');
            }
        }
    }
    out.trim().to_string() + "\n"
}

fn blocks_to_text(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        match block {
            Block::Heading(_, text) | Block::Paragraph(text) | Block::Quote(text) => {
                out.push_str(text);
                out.push_str("\n\n");
            }
            Block::Code(text) => {
                out.push_str(text.trim_end());
                out.push_str("\n\n");
            }
            Block::List { ordered, items } => {
                for (i, item) in items.iter().enumerate() {
                    if *ordered {
                        out.push_str(&format!("{i}. "));
                    } else {
                        out.push_str("• ");
                    }
                    out.push_str(item);
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Table(rows) => {
                for row in rows {
                    out.push_str(&row.join("\t"));
                    out.push('\n');
                }
                out.push('\n');
            }
        }
    }
    out.trim().to_string() + "\n"
}

// ---------- Tulis DOCX ----------

fn write_docx(blocks: &[Block], output: &Path) -> Result<(), ConvError> {
    use docx_rs::{Docx, Paragraph, Run, Style, StyleType};

    let mut docx = Docx::new();
    for level in 1..=6 {
        docx = docx.add_style(Style::new(format!("Heading{level}"), StyleType::Paragraph));
    }

    for block in blocks {
        docx = match block {
            Block::Heading(level, text) => {
                let style = format!("Heading{level}");
                docx.add_paragraph(
                    Paragraph::new()
                        .style(style.as_str())
                        .add_run(Run::new().add_text(text.as_str())),
                )
            }
            Block::Paragraph(text) => {
                // Baris dalam paragraf dipisah break baris (bukan paragraf baru).
                let mut run = Run::new();
                for (i, line) in text.split('\n').enumerate() {
                    if i > 0 {
                        run = run.add_break(docx_rs::BreakType::TextWrapping);
                    }
                    run = run.add_text(line);
                }
                docx.add_paragraph(Paragraph::new().add_run(run))
            }
            Block::Quote(text) => docx.add_paragraph(
                Paragraph::new().add_run(Run::new().add_text(text.as_str()).italic()),
            ),
            Block::Code(text) => {
                let mut paragraph = Paragraph::new();
                for (i, line) in text.trim_end().lines().enumerate() {
                    if i > 0 {
                        paragraph = paragraph.add_run(Run::new().add_text("\n"));
                    }
                    paragraph = paragraph.add_run(Run::new().add_text(line));
                }
                docx.add_paragraph(paragraph)
            }
            Block::List { ordered, items } => {
                let mut docx = docx;
                for (i, item) in items.iter().enumerate() {
                    let prefix = if *ordered {
                        format!("{}. ", i + 1)
                    } else {
                        "• ".to_string()
                    };
                    docx = docx.add_paragraph(
                        Paragraph::new().add_run(Run::new().add_text(format!("{prefix}{item}"))),
                    );
                }
                docx
            }
            Block::Table(rows) => {
                use docx_rs::{Table, TableCell, TableRow};
                let table_rows: Vec<TableRow> = rows
                    .iter()
                    .map(|row| {
                        TableRow::new(
                            row.iter()
                                .map(|c| {
                                    TableCell::new().add_paragraph(
                                        Paragraph::new().add_run(Run::new().add_text(c.as_str())),
                                    )
                                })
                                .collect(),
                        )
                    })
                    .collect();
                if table_rows.is_empty() {
                    docx
                } else {
                    docx.add_table(Table::new(table_rows))
                }
            }
        };
    }

    let file = std::fs::File::create(output)?;
    docx.build()
        .pack(file)
        .map_err(|e| ConvError::Doc(format!("Gagal menulis DOCX: {e}")))?;
    Ok(())
}

/// Menulis DOCX dari teks yang diekstrak per halaman PDF.
///
/// Satu paragraf = teks di antara baris kosong; baris yang terlipat di dalam satu blok
/// disatukan dengan spasi agar hasilnya mengalir sebagai paragraf, bukan potongan baris.
/// Setiap halaman PDF dimulai di halaman baru.
pub fn write_text_docx(pages: &[String], output: &Path) -> Result<(), ConvError> {
    use docx_rs::{Docx, Paragraph, Run};

    let mut docx = Docx::new();
    for (page_index, page) in pages.iter().enumerate() {
        let paragraphs = pdf_text_paragraphs(page);
        if paragraphs.is_empty() {
            continue;
        }
        for (i, text) in paragraphs.iter().enumerate() {
            docx = docx.add_paragraph(
                Paragraph::new()
                    .page_break_before(page_index > 0 && i == 0)
                    .add_run(Run::new().add_text(text.as_str())),
            );
        }
    }

    let file = std::fs::File::create(output)?;
    docx.build()
        .pack(file)
        .map_err(|e| ConvError::Doc(format!("Gagal menulis DOCX: {e}")))?;
    Ok(())
}

/// Teks hasil ekstraksi Pdfium -> daftar paragraf yang enak dibaca.
fn pdf_text_paragraphs(page: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for line in page.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            continue;
        }
        if !current.is_empty() {
            // Tanda hubung di akhir baris berarti kata terpotong: sambung tanpa spasi.
            let tight = current.ends_with('-')
                || trimmed.starts_with(|c: char| matches!(c, ',' | '.' | ';' | ':' | ')' | ']' | '}' | '!' | '?'));
            if !tight {
                current.push(' ');
            }
        }
        current.push_str(trimmed);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

// ---------- Tulis PDF ----------
//
// `genpdf` menangani pembungkusan baris, spasi, dan paginasi A4. Yang dirender hanya teks
// terstruktur (heading, paragraf, daftar, kutipan, kode); gambar/tabel dari DOCX tidak ikut.

fn write_pdf(blocks: &[Block], output: &Path, title: &str) -> Result<(), ConvError> {
    use genpdf::{
        elements,
        style::{Color, Style, StyledString},
        Document, Margins, SimplePageDecorator, Size,
    };

    const BODY: Color = Color::Rgb(31, 35, 41);
    const HEADING: Color = Color::Rgb(15, 23, 42);
    const MUTED: Color = Color::Rgb(85, 92, 104);
    const RULE: Color = Color::Rgb(203, 209, 218);

    let body = load_family(
        &["arial.ttf", "segoeui.ttf", "Arial.ttf", "DejaVuSans.ttf", "LiberationSans-Regular.ttf"],
        &["arialbd.ttf", "segoeuib.ttf", "Arial Bold.ttf", "DejaVuSans-Bold.ttf", "LiberationSans-Bold.ttf"],
        &["ariali.ttf", "segoeuii.ttf", "Arial Italic.ttf", "DejaVuSans-Oblique.ttf", "LiberationSans-Italic.ttf"],
        &["arialbi.ttf", "segoeuiz.ttf", "Arial Bold Italic.ttf", "DejaVuSans-BoldOblique.ttf", "LiberationSans-BoldItalic.ttf"],
    )
    .ok_or_else(|| {
        ConvError::Doc(
            "Font sistem tidak ditemukan. Arial/DejaVu/Liberation diperlukan untuk membuat PDF"
                .into(),
        )
    })?;
    let mono = load_family(
        &["consola.ttf", "cour.ttf", "DejaVuSansMono.ttf", "LiberationMono-Regular.ttf"],
        &["consolab.ttf", "courbd.ttf", "DejaVuSansMono-Bold.ttf", "LiberationMono-Bold.ttf"],
        &["consolai.ttf", "couri.ttf", "DejaVuSansMono-Oblique.ttf", "LiberationMono-Italic.ttf"],
        &["consolaz.ttf", "courbi.ttf", "DejaVuSansMono-BoldOblique.ttf", "LiberationMono-BoldItalic.ttf"],
    );

    let mut doc = Document::new(body);
    doc.set_title(title);
    doc.set_font_size(11);
    doc.set_line_spacing(1.55);
    doc.set_paper_size(Size::new(210, 297));
    let mut decorator = SimplePageDecorator::new();
    decorator.set_margins(Margins::vh(22, 25));
    doc.set_page_decorator(decorator);

    let mono_family = mono.map(|family| doc.add_font_family(family));
    let body_style = Style::new().with_color(BODY);

    for block in blocks {
        match block {
            Block::Heading(level, text) => {
                let (size, before, after) = match level {
                    1 => (21, 1.6, 0.55),
                    2 => (17, 1.25, 0.5),
                    3 => (14, 0.95, 0.4),
                    _ => (12, 0.8, 0.35),
                };
                doc.push(elements::Break::new(before));
                doc.push(elements::Paragraph::new(StyledString::new(
                    text.clone(),
                    Style::new()
                        .bold()
                        .with_font_size(size)
                        .with_line_spacing(1.15)
                        .with_color(HEADING),
                )));
                doc.push(elements::Break::new(after));
            }
            Block::Paragraph(text) => {
                if text.trim().is_empty() {
                    continue;
                }
                // Satu elemen per baris agar pemisah baris tetap terlihat.
                for line in text.split('\n') {
                    doc.push(elements::Paragraph::new(StyledString::new(line.to_string(), body_style)));
                }
                doc.push(elements::Break::new(0.7));
            }
            Block::Quote(text) => {
                if text.trim().is_empty() {
                    continue;
                }
                doc.push(elements::PaddedElement::new(
                    elements::Paragraph::new(StyledString::new(
                        text.clone(),
                        Style::new().italic().with_color(MUTED),
                    )),
                    Margins::trbl(0, 0, 0, 6),
                ));
                doc.push(elements::Break::new(0.7));
            }
            Block::Code(text) => {
                let code_text = text.trim_end();
                if code_text.is_empty() {
                    continue;
                }
                let mut style = Style::new()
                    .with_font_size(9)
                    .with_line_spacing(1.4)
                    .with_color(BODY);
                if let Some(family) = mono_family {
                    style = style.with_font_family(family);
                }
                let mut layout = elements::LinearLayout::vertical();
                for line in code_text.lines() {
                    layout.push(elements::Paragraph::new(StyledString::new(
                        if line.is_empty() { " ".to_string() } else { line.to_string() },
                        style,
                    )));
                }
                let padded = elements::PaddedElement::new(layout, Margins::trbl(3, 3, 3, 4));
                let framed = elements::FramedElement::new(padded);
                doc.push(elements::Break::new(0.35));
                doc.push(elements::StyledElement::new(
                    framed,
                    Style::new().with_color(RULE),
                ));
                doc.push(elements::Break::new(0.85));
            }
            Block::List { ordered, items } => {
                if items.is_empty() {
                    continue;
                }
                let point = |item: &String| {
                    elements::PaddedElement::new(
                        elements::Paragraph::new(StyledString::new(item.clone(), body_style)),
                        Margins::trbl(0, 0, 1, 0),
                    )
                };
                if *ordered {
                    let mut list = elements::OrderedList::new();
                    for item in items {
                        list.push(point(item));
                    }
                    doc.push(list);
                } else {
                    let mut list = elements::UnorderedList::new();
                    for item in items {
                        list.push(point(item));
                    }
                    doc.push(list);
                }
                doc.push(elements::Break::new(0.6));
            }
            Block::Table(rows) => {
                let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
                if cols == 0 {
                    continue;
                }
                let mut table = elements::TableLayout::new(vec![1; cols]);
                table.set_cell_decorator(elements::FrameCellDecorator::new(true, true, false));
                for row in rows {
                    let mut r = table.row();
                    for i in 0..cols {
                        let text = row.get(i).cloned().unwrap_or_default();
                        r = r.element(elements::PaddedElement::new(
                            elements::Paragraph::new(StyledString::new(text, body_style)),
                            Margins::vh(1, 2),
                        ));
                    }
                    r.push().map_err(|e| ConvError::Doc(format!("Tabel PDF tidak valid: {e}")))?;
                }
                doc.push(table);
                doc.push(elements::Break::new(0.8));
            }
        }
    }

    doc.render_to_file(output)
        .map_err(|e| ConvError::Doc(format!("Gagal menulis PDF: {e}")))
}

/// Folder font bawaan sistem, sesuai platform. Dipakai untuk memuat TTF tanpa aset tambahan.
fn font_dirs() -> Vec<std::path::PathBuf> {
    use std::path::PathBuf;
    let mut dirs = Vec::new();
    if cfg!(windows) {
        if let Ok(windir) = std::env::var("WINDIR") {
            dirs.push(PathBuf::from(windir).join("Fonts"));
        }
        dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
        dirs.push(PathBuf::from(
            std::env::var("LOCALAPPDATA").unwrap_or_default(),
        ).join(r"Microsoft\Windows\Fonts"));
    } else if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        dirs.push(PathBuf::from("/Library/Fonts"));
    } else {
        dirs.push(PathBuf::from("/usr/share/fonts/truetype/dejavu"));
        dirs.push(PathBuf::from("/usr/share/fonts/truetype/liberation"));
        dirs.push(PathBuf::from("/usr/share/fonts/truetype/liberation2"));
        dirs.push(PathBuf::from("/usr/share/fonts"));
    }
    dirs
}

fn load_font(files: &[&str]) -> Option<genpdf::fonts::FontData> {
    for dir in font_dirs() {
        for name in files {
            let path = dir.join(name);
            if path.is_file() {
                if let Ok(data) = genpdf::fonts::FontData::load(&path, None) {
                    return Some(data);
                }
            }
        }
    }
    None
}

fn load_family(
    regular: &[&str],
    bold: &[&str],
    italic: &[&str],
    bold_italic: &[&str],
) -> Option<genpdf::fonts::FontFamily<genpdf::fonts::FontData>> {
    let regular = load_font(regular)?;
    let bold = load_font(bold).unwrap_or_else(|| regular.clone());
    let italic = load_font(italic).unwrap_or_else(|| regular.clone());
    let bold_italic = load_font(bold_italic).unwrap_or_else(|| bold.clone());
    Some(genpdf::fonts::FontFamily {
        regular,
        bold,
        italic,
        bold_italic,
    })
}

// ---------- Baca DOCX ----------

fn read_docx(path: &Path) -> Result<Vec<Block>, ConvError> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| ConvError::Doc(format!("DOCX tidak valid: {e}")))?;
    // Batas ukuran hasil dekompresi: lindungi dari zip bomb.
    const MAX_DOC_XML: u64 = 64 * 1024 * 1024;
    const MAX_NUMBERING_XML: u64 = 4 * 1024 * 1024;
    let mut xml = String::new();
    let part = archive
        .by_name("word/document.xml")
        .map_err(|e| ConvError::Doc(format!("Bagian document.xml tidak ditemukan: {e}")))?;
    part.take(MAX_DOC_XML + 1).read_to_string(&mut xml)?;
    if xml.len() as u64 > MAX_DOC_XML {
        return Err(ConvError::Doc("Isi DOCX terlalu besar untuk dikonversi".into()));
    }
    // numbering.xml opsional: tanpa itu (atau bila terlalu besar) semua daftar dianggap bullet.
    let mut numbering_xml = String::new();
    let has_numbering = match archive.by_name("word/numbering.xml") {
        Ok(f) => f.take(MAX_NUMBERING_XML + 1).read_to_string(&mut numbering_xml).is_ok()
            && numbering_xml.len() as u64 <= MAX_NUMBERING_XML,
        Err(_) => false,
    };
    let numbering = if has_numbering { parse_numbering(&numbering_xml) } else { HashMap::new() };
    parse_docx_xml(&xml, &numbering)
}

/// Peta `numId:ilvl` -> daftar bernomor? (numFmt selain `bullet`/`none`).
fn parse_numbering(xml: &str) -> HashMap<String, bool> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(xml);
    // abstractNumId -> (ilvl -> ordered)
    let mut abstracts: HashMap<String, HashMap<String, bool>> = HashMap::new();
    let mut nums: Vec<(String, String)> = Vec::new();
    let mut cur_abs: Option<String> = None;
    let mut cur_lvl: Option<String> = None;
    let mut cur_num: Option<String> = None;
    loop {
        let (e, start) = match reader.read_event() {
            Ok(Event::Eof) | Err(_) => break,
            Ok(Event::Start(e)) => (e, true),
            Ok(Event::Empty(e)) => (e, false),
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"w:abstractNum" => cur_abs = None,
                    b"w:lvl" => cur_lvl = None,
                    b"w:num" => cur_num = None,
                    _ => {}
                }
                continue;
            }
            _ => continue,
        };
        match e.name().as_ref() {
            b"w:abstractNum" if start => cur_abs = attr_value(&e, b"w:abstractNumId"),
            b"w:lvl" if start => cur_lvl = attr_value(&e, b"w:ilvl"),
            b"w:num" if start => cur_num = attr_value(&e, b"w:numId"),
            b"w:numFmt" => {
                if let (Some(a), Some(l), Some(fmt)) = (&cur_abs, &cur_lvl, attr_value(&e, b"w:val")) {
                    let ordered = fmt != "bullet" && fmt != "none";
                    abstracts.entry(a.clone()).or_default().insert(l.clone(), ordered);
                }
            }
            b"w:abstractNumId" => {
                if let (Some(n), Some(a)) = (&cur_num, attr_value(&e, b"w:val")) {
                    nums.push((n.clone(), a));
                }
            }
            _ => {}
        }
    }
    let mut map = HashMap::new();
    for (num, abs) in nums {
        if let Some(levels) = abstracts.get(&abs) {
            for (lvl, ordered) in levels {
                map.insert(format!("{num}:{lvl}"), *ordered);
            }
        }
    }
    map
}

fn parse_docx_xml(xml: &str, numbering: &HashMap<String, bool>) -> Result<Vec<Block>, ConvError> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut blocks = Vec::new();
    let mut text = String::new();
    let mut heading: Option<u8> = None;
    let mut in_paragraph = false;
    let mut in_text = false;
    let mut ordered: Option<bool> = None;
    let mut in_list_item = false;
    let mut num_id: Option<String> = None;
    let mut ilvl = String::from("0");
    let mut style_ordered: Option<bool> = None;
    // Tabel: sel berisi beberapa paragraf; tabel bersarang dibaca sebagai bagian sel terluar.
    let mut table_depth = 0usize;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();

    loop {
        match reader.read_event() {
            Err(e) => return Err(ConvError::Doc(format!("XML DOCX tidak valid: {e}"))),
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"w:p" => {
                    in_paragraph = true;
                    text.clear();
                    heading = None;
                    num_id = None;
                    ilvl = String::from("0");
                    style_ordered = None;
                }
                b"w:pStyle" => {
                    if let Some(value) = attr_value(&e, b"w:val") {
                        heading = style_heading(&value);
                        if value == "ListParagraph" || value.starts_with("List") {
                            in_list_item = true;
                        }
                        if value.starts_with("ListNumber") {
                            style_ordered = Some(true);
                        } else if value.starts_with("ListBullet") {
                            style_ordered = Some(false);
                        }
                    }
                }
                b"w:numPr" => in_list_item = true,
                b"w:t" => in_text = true,
                b"w:tbl" => {
                    table_depth += 1;
                    if table_depth == 1 {
                        rows.clear();
                    }
                }
                b"w:tr" if table_depth == 1 => row.clear(),
                b"w:tc" if table_depth == 1 => cell.clear(),
                b"w:tab" => text.push('\t'),
                b"w:br" | b"w:cr" => text.push('\n'),
                _ => {}
            },
            Ok(Event::Empty(e)) => match e.name().as_ref() {
                b"w:pStyle" => {
                    if let Some(value) = attr_value(&e, b"w:val") {
                        heading = style_heading(&value);
                        if value == "ListParagraph" || value.starts_with("List") {
                            in_list_item = true;
                        }
                        if value.starts_with("ListNumber") {
                            style_ordered = Some(true);
                        } else if value.starts_with("ListBullet") {
                            style_ordered = Some(false);
                        }
                    }
                }
                b"w:numPr" => in_list_item = true,
                b"w:numId" => num_id = attr_value(&e, b"w:val"),
                b"w:ilvl" => ilvl = attr_value(&e, b"w:val").unwrap_or_else(|| "0".into()),
                b"w:tab" => text.push('\t'),
                b"w:br" | b"w:cr" => text.push('\n'),
                _ => {}
            },
            Ok(Event::Text(e)) => {
                if in_text {
                    let decoded = e
                        .unescape()
                        .map_err(|err| ConvError::Doc(format!("Teks DOCX tidak valid: {err}")))?;
                    text.push_str(&decoded);
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"w:t" => in_text = false,
                b"w:p" => {
                    if in_paragraph {
                        if table_depth > 0 {
                            let t = text.trim();
                            if !t.is_empty() {
                                if !cell.is_empty() {
                                    cell.push('\n');
                                }
                                cell.push_str(t);
                            }
                        } else {
                            let kind = num_id
                                .as_ref()
                                .and_then(|n| numbering.get(&format!("{n}:{ilvl}")).copied())
                                .or(style_ordered);
                            push_docx_paragraph(&mut blocks, text.trim(), heading, in_list_item, kind, &mut ordered);
                        }
                    }
                    in_paragraph = false;
                    in_list_item = false;
                }
                b"w:tc" if table_depth == 1 => row.push(std::mem::take(&mut cell)),
                b"w:tr" if table_depth == 1 => rows.push(std::mem::take(&mut row)),
                b"w:tbl" => {
                    table_depth = table_depth.saturating_sub(1);
                    if table_depth == 0 {
                        ordered = None;
                        if !rows.is_empty() {
                            blocks.push(Block::Table(std::mem::take(&mut rows)));
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    Ok(blocks)
}

fn push_docx_paragraph(
    blocks: &mut Vec<Block>,
    text: &str,
    heading: Option<u8>,
    in_list_item: bool,
    list_kind: Option<bool>,
    ordered: &mut Option<bool>,
) {
    if text.is_empty() {
        return;
    }
    if let Some(level) = heading {
        *ordered = None;
        blocks.push(Block::Heading(level, text.to_string()));
        return;
    }
    if in_list_item {
        // Jenis dari numbering.xml/gaya bila diketahui; jika tidak, ikuti item sebelumnya (default bullet).
        let kind = list_kind.unwrap_or(ordered.unwrap_or(false));
        *ordered = Some(kind);
        let same = matches!(
            blocks.last(),
            Some(Block::List { ordered, .. }) if *ordered == kind
        );
        if same {
            if let Some(Block::List { items, .. }) = blocks.last_mut() {
                items.push(text.to_string());
            }
        } else {
            blocks.push(Block::List {
                ordered: kind,
                items: vec![text.to_string()],
            });
        }
        return;
    }
    *ordered = None;
    blocks.push(Block::Paragraph(text.to_string()));
}

fn style_heading(style: &str) -> Option<u8> {
    let lower = style.to_ascii_lowercase();
    if lower == "title" {
        return Some(1);
    }
    let rest = lower.strip_prefix("heading")?.trim();
    rest.parse::<u8>().ok().filter(|n| (1..=6).contains(n))
}

fn attr_value(event: &quick_xml::events::BytesStart<'_>, name: &[u8]) -> Option<String> {
    for attr in event.attributes().flatten() {
        if attr.key.as_ref() == name {
            return attr.unescape_value().ok().map(|v| v.into_owned());
        }
    }
    None
}

/// Lokasi `soffice` (PATH atau folder standar tiap OS). Dicari sekali lalu dicache.
pub fn soffice_path() -> Option<std::path::PathBuf> {
    use std::{path::PathBuf, sync::OnceLock};
    static CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let exe = if cfg!(windows) { "soffice.exe" } else { "soffice" };
            let mut cands: Vec<PathBuf> = Vec::new();
            if let Some(path) = std::env::var_os("PATH") {
                cands.extend(std::env::split_paths(&path).map(|d| d.join(exe)));
            }
            if cfg!(windows) {
                for var in ["ProgramFiles", "ProgramFiles(x86)"] {
                    if let Some(base) = std::env::var_os(var) {
                        cands.push(PathBuf::from(base).join("LibreOffice").join("program").join(exe));
                    }
                }
                cands.push(PathBuf::from(r"C:\Program Files\LibreOffice\program\soffice.exe"));
            } else if cfg!(target_os = "macos") {
                cands.push(PathBuf::from("/Applications/LibreOffice.app/Contents/MacOS/soffice"));
            } else {
                cands.push(PathBuf::from("/usr/bin/soffice"));
                cands.push(PathBuf::from("/opt/libreoffice/program/soffice"));
            }
            cands.into_iter().find(|p| p.is_file())
        })
        .clone()
}

/// DOCX -> PDF lewat LibreOffice headless agar tata letak asli (tabel, gambar, jarak) terjaga.
/// Bekerja di folder sementara terpisah, jadi tidak pernah menimpa berkas milik pengguna.
pub fn convert_with_libreoffice(input: &Path, output: &Path, to: Format, cancel: &CancelToken) -> Result<(), ConvError> {
    if to != Format::Pdf {
        return Err(ConvError::Doc("Target tidak didukung oleh LibreOffice".into()));
    }
    let soffice = soffice_path().ok_or(ConvError::LibreOfficeMissing)?;
    let stem = input
        .file_stem()
        .ok_or_else(|| ConvError::Doc("Nama berkas input tidak valid".into()))?;

    let work = std::env::temp_dir().join(format!("omniwidget-lo-{}-{}", std::process::id(), nanos()));
    std::fs::create_dir_all(&work)?;
    let profile = work.join("profile");
    let result = (|| -> Result<(), ConvError> {
        let mut cmd = Command::new(&soffice);
        cmd.arg("--headless")
            .arg("--norestore")
            .arg("--nolockcheck")
            .arg(format!("-env:UserInstallation={}", file_url(&profile)))
            .args(["--convert-to", "pdf:writer_pdf_Export", "--outdir"])
            .arg(&work)
            .arg(input)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| ConvError::LibreOfficeFailed(format!("Gagal menjalankan LibreOffice: {e}")))?;
        // Jangan `status()`: soffice bisa menggantung. Poll agar pembatalan & batas waktu berlaku.
        let size = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
        let deadline = std::time::Instant::now() + lo_timeout(size);
        let status = loop {
            if let Some(st) = child.try_wait()? {
                break st;
            }
            if cancel.load(Ordering::Relaxed) || std::time::Instant::now() >= deadline {
                // Windows: soffice.exe hanya peluncur; soffice.bin anaknya. Matikan seluruh pohon dulu.
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = Command::new("taskkill")
                        .args(["/T", "/F", "/PID", &child.id().to_string()])
                        .stdin(std::process::Stdio::null())
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
                        .status();
                }
                let _ = child.kill();
                let _ = child.wait();
                if cancel.load(Ordering::Relaxed) {
                    return Err(ConvError::Cancelled);
                }
                return Err(ConvError::LibreOfficeFailed("LibreOffice tidak merespons (batas waktu habis)".into()));
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        if !status.success() {
            return Err(ConvError::LibreOfficeFailed("LibreOffice mengembalikan status gagal".into()));
        }
        let produced = work.join(format!("{}.pdf", stem.to_string_lossy()));
        if !produced.is_file() {
            return Err(ConvError::LibreOfficeFailed("Berkas hasil LibreOffice tidak ditemukan".into()));
        }
        // rename gagal lintas drive: salin lalu hapus.
        if std::fs::rename(&produced, output).is_err() {
            std::fs::copy(&produced, output)?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Batas waktu LibreOffice: 120 dtk + 30 dtk per MB input, maksimal 10 menit.
fn lo_timeout(bytes: u64) -> std::time::Duration {
    let mb = bytes.div_ceil(1024 * 1024);
    std::time::Duration::from_secs((120 + 30 * mb).min(600))
}

/// URL `file:///` dengan percent-encoding (spasi, non-ASCII) untuk argumen `-env:UserInstallation`.
fn file_url(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file:///");
    for b in raw.trim_start_matches('/').bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b':' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_ke_markdown_mempertahankan_struktur_dasar() {
        let md = html_to_markdown(
            "<h1>Judul</h1><p>Halo <b>dunia</b> dan <a href=\"https://contoh.id\">tautan</a>.</p>\
             <ul><li>satu</li><li>dua</li></ul><pre><code>let x = 1;</code></pre>",
        );
        assert!(md.contains("# Judul"), "md:\n{md}");
        assert!(md.contains("**dunia**"), "md:\n{md}");
        assert!(md.contains("[tautan](https://contoh.id)"), "md:\n{md}");
        assert!(md.contains("- satu"), "md:\n{md}");
        assert!(md.contains("let x = 1;"), "md:\n{md}");
    }

    #[test]
    fn markdown_diurai_menjadi_blok() {
        let md = "# Judul\n\nParagraf **tebal** dan `kode`.\n\n- satu\n- dua\n\n1. awal\n2. akhir\n\n> kutipan\n\n```\nbaris kode\n```\n";
        let blocks = parse_markdown(md);
        assert_eq!(blocks[0], Block::Heading(1, "Judul".into()));
        assert!(
            matches!(&blocks[1], Block::Paragraph(t) if t.contains("tebal") && !t.contains("**")),
            "blok: {blocks:?}"
        );
        assert!(
            blocks.iter().any(|b| matches!(b, Block::List { ordered: false, items } if items == &["satu", "dua"])),
            "blok: {blocks:?}"
        );
        assert!(
            blocks.iter().any(|b| matches!(b, Block::List { ordered: true, items } if items == &["awal", "akhir"])),
            "blok: {blocks:?}"
        );
        assert!(blocks.iter().any(|b| matches!(b, Block::Quote(t) if t == "kutipan")), "blok: {blocks:?}");
        assert!(blocks.iter().any(|b| matches!(b, Block::Code(t) if t.contains("baris kode"))), "blok: {blocks:?}");
    }

    #[test]
    fn docx_ditulis_lalu_dibaca_kembali() {
        let blocks = vec![
            Block::Heading(1, "Judul Laporan".into()),
            Block::Paragraph("Isi paragraf pertama.".into()),
            Block::Heading(2, "Rincian".into()),
            Block::Paragraph("Isi paragraf kedua.".into()),
        ];
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("laporan.docx");
        write_docx(&blocks, &path).expect("tulis DOCX");

        let back = read_docx(&path).expect("baca DOCX");
        assert!(back.contains(&Block::Heading(1, "Judul Laporan".into())), "hasil: {back:?}");
        assert!(back.contains(&Block::Heading(2, "Rincian".into())), "hasil: {back:?}");
        assert!(back.contains(&Block::Paragraph("Isi paragraf pertama.".into())), "hasil: {back:?}");
        assert!(back.contains(&Block::Paragraph("Isi paragraf kedua.".into())), "hasil: {back:?}");
    }

    #[test]
    fn konversi_markdown_ke_docx_utuh() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("masukan.md");
        let output = dir.path().join("keluaran.docx");
        std::fs::write(&input, "# Halo\n\nDunia **tebal**.\n").unwrap();

        let cancel: CancelToken = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        convert(&input, &output, Format::Md, Format::Docx, &cancel, &|_| {}).expect("konversi");
        let blocks = read_docx(&output).expect("baca hasil");
        assert!(blocks.iter().any(|b| matches!(b, Block::Heading(1, t) if t == "Halo")), "blok: {blocks:?}");
    }

    #[test]
    fn konversi_docx_ke_html_dan_txt() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("sumber.docx");
        write_docx(
            &[
                Block::Heading(1, "Judul".into()),
                Block::Paragraph("Halo dunia.".into()),
            ],
            &docx,
        )
        .unwrap();

        let cancel: CancelToken = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let html_path = dir.path().join("hasil.html");
        convert(&docx, &html_path, Format::Docx, Format::Html, &cancel, &|_| {}).unwrap();
        let html = std::fs::read_to_string(&html_path).unwrap();
        assert!(html.contains("<h1>Judul</h1>"), "html: {html}");
        assert!(html.contains("<p>Halo dunia.</p>"), "html: {html}");

        let txt_path = dir.path().join("hasil.txt");
        convert(&docx, &txt_path, Format::Docx, Format::Txt, &cancel, &|_| {}).unwrap();
        let txt = std::fs::read_to_string(&txt_path).unwrap();
        assert!(txt.contains("Judul"));
        assert!(txt.contains("Halo dunia."));
        assert!(!txt.contains('#'));
    }

    #[test]
    fn konversi_dokumen_ke_pdf_menghasilkan_pdf_valid() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("masukan.md");
        std::fs::write(
            &input,
            "# Judul PDF\n\nParagraf isi dokumen.\n\n- satu\n- dua\n\n1. awal\n2. akhir\n\n> kutipan\n\n```\nlet x = 1;\n```\n",
        )
        .unwrap();
        let output = dir.path().join("keluaran.pdf");

        let cancel: CancelToken = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        convert(&input, &output, Format::Md, Format::Pdf, &cancel, &|_| {}).expect("konversi PDF");

        let bytes = std::fs::read(&output).expect("baca PDF");
        assert!(bytes.starts_with(b"%PDF"), "header bukan PDF: {}", bytes.len());
        assert!(bytes.len() > 1_000, "PDF terlalu kecil: {}", bytes.len());

        // Validasi struktural: Pdfium harus bisa membuka hasilnya dan menemukan minimal satu halaman.
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
        let lib = pdfium_render::prelude::Pdfium::pdfium_platform_library_name_at_path(&dir);
        if lib.is_file() {
            use pdfium_render::prelude::Pdfium;
            let pdfium = Pdfium::new(
                Pdfium::bind_to_library(&lib).expect("muat pustaka pdfium"),
            );
            let pdf = pdfium
                .load_pdf_from_file(output.to_str().unwrap(), None)
                .expect("PDF hasil harus bisa dibuka");
            assert!(pdf.pages().len() >= 1, "PDF tanpa halaman");
        } else {
            eprintln!("dilewati validasi pdfium: {} tidak ada", lib.display());
        }
    }

    #[test]
    fn tabel_docx_bolak_balik_dan_ke_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("tabel.docx");
        let table = Block::Table(vec![
            vec!["Nama".into(), "Nilai".into()],
            vec!["A".into(), "1".into()],
        ]);
        write_docx(&[Block::Paragraph("Sebelum".into()), table.clone()], &docx).unwrap();
        let back = read_docx(&docx).unwrap();
        assert!(back.contains(&table), "hasil: {back:?}");

        let cancel: CancelToken = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let pdf = dir.path().join("tabel.pdf");
        convert(&docx, &pdf, Format::Docx, Format::Pdf, &cancel, &|_| {}).expect("tabel ke PDF");
        assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
    }

    #[test]
    fn docx_ke_pdf_juga_menghasilkan_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let docx = dir.path().join("sumber.docx");
        write_docx(
            &[
                Block::Heading(1, "Laporan".into()),
                Block::Paragraph("Isi laporan.".into()),
            ],
            &docx,
        )
        .unwrap();
        let output = dir.path().join("hasil.pdf");

        let cancel: CancelToken = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        convert(&docx, &output, Format::Docx, Format::Pdf, &cancel, &|_| {}).expect("konversi PDF");

        let bytes = std::fs::read(&output).unwrap();
        assert!(bytes.starts_with(b"%PDF"), "header bukan PDF");
    }

    #[test]
    fn pdf_ke_docx_mempertahankan_teks() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("sumber.md");
        std::fs::write(&input, "# Judul\n\nParagraf uji konversi.\n").unwrap();

        let cancel: CancelToken = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let pdf = dir.path().join("antara.pdf");
        convert(&input, &pdf, Format::Md, Format::Pdf, &cancel, &|_| {}).unwrap();

        let lib_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
        let lib = if cfg!(windows) {
            lib_dir.join("pdfium.dll")
        } else if cfg!(target_os = "macos") {
            lib_dir.join("libpdfium.dylib")
        } else {
            lib_dir.join("libpdfium.so")
        };
        if !lib.is_file() {
            eprintln!("dilewati: {} tidak ada", lib.display());
            return;
        }

        let docx = dir.path().join("hasil.docx");
        crate::plugins::converter::pdf::convert(
            &pdf,
            &docx,
            Format::Docx,
            crate::plugins::converter::pdf::Pages::All,
            &lib_dir,
            &cancel,
            &|_| {},
        )
        .expect("PDF ke DOCX");

        let bytes = std::fs::read(&docx).unwrap();
        assert_eq!(&bytes[..2], b"PK", "DOCX bukan arsip ZIP");

        let blocks = read_docx(&docx).unwrap();
        let text = blocks_to_text(&blocks);
        assert!(text.contains("Judul"), "teks judul hilang: {text}");
        assert!(text.contains("Paragraf uji"), "teks paragraf hilang: {text}");
    }

    #[test]
    fn teks_polos_tidak_ditafsirkan_sebagai_markdown() {
        let blocks = parse_plain_text("# bukan judul\nbaris dua\r\n\r\n<b>x</b> & *y*\n");
        assert_eq!(blocks.len(), 2, "blok: {blocks:?}");
        assert_eq!(blocks[0], Block::Paragraph("# bukan judul\nbaris dua".into()));
        let html = plain_blocks_to_html(&blocks);
        assert!(html.contains("<p># bukan judul<br>\nbaris dua</p>"), "html: {html}");
        assert!(html.contains("<p>&lt;b&gt;x&lt;/b&gt; &amp; *y*</p>"), "html: {html}");
        let md = plain_blocks_to_markdown(&blocks);
        assert!(md.starts_with("\\# bukan judul\\\nbaris dua"), "md: {md}");
        assert!(md.contains("\\*y\\*"), "md: {md}");
        assert!(md.contains("\\&"), "& di-escape: {md}");
        assert!(!matches!(parse_markdown(&md)[0], Block::Heading(..)), "md: {md}");
        // Baris lanjutan yang mirip daftar tidak menjadi daftar; hard break dan entitas tetap teks.
        let md = plain_blocks_to_markdown(&parse_plain_text("satu\n- dua &amp;"));
        let html = markdown_to_html(&md);
        assert!(html.contains("satu<br />\n- dua &amp;amp;"), "html: {html}");
    }

    #[test]
    fn baris_teks_polos_dipertahankan_di_docx_dan_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let txt = dir.path().join("a.txt");
        std::fs::write(&txt, "baris satu\nbaris dua\n").unwrap();
        let docx = dir.path().join("a.docx");
        let cancel = CancelToken::default();
        convert(&txt, &docx, Format::Txt, Format::Docx, &cancel, &|_| {}).unwrap();
        let mut xml = String::new();
        zip::ZipArchive::new(std::fs::File::open(&docx).unwrap())
            .unwrap()
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains("textWrapping"), "break baris hilang");
        let pdf = dir.path().join("a.pdf");
        if convert(&txt, &pdf, Format::Txt, Format::Pdf, &cancel, &|_| {}).is_ok() {
            assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
        }
    }

    #[test]
    fn batas_waktu_libreoffice_bertambah_dengan_ukuran() {
        assert_eq!(lo_timeout(0).as_secs(), 120);
        assert_eq!(lo_timeout(2 * 1024 * 1024).as_secs(), 180);
        assert_eq!(lo_timeout(1 << 40).as_secs(), 600);
    }

    #[test]
    fn daftar_bernomor_docx_dari_numbering() {
        let numbering = parse_numbering(
            r#"<w:numbering><w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum>
            <w:abstractNum w:abstractNumId="8"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
            <w:num w:numId="1"><w:abstractNumId w:val="7"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="8"/></w:num></w:numbering>"#,
        );
        let item = |id: &str, t: &str| {
            format!(r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="{id}"/></w:numPr></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>"#)
        };
        let xml = format!("<w:document><w:body>{}{}{}</w:body></w:document>", item("1", "a"), item("1", "b"), item("2", "c"));
        let blocks = parse_docx_xml(&xml, &numbering).unwrap();
        assert_eq!(
            blocks,
            vec![
                Block::List { ordered: true, items: vec!["a".into(), "b".into()] },
                Block::List { ordered: false, items: vec!["c".into()] },
            ]
        );
    }

    #[test]
    fn url_profil_libreoffice_di_encode() {
        let u = file_url(Path::new("/tmp/data saya/café"));
        assert_eq!(u, "file:///tmp/data%20saya/caf%C3%A9");
    }
}
