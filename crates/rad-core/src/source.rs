use crate::{Result, components::event_type, model::{Handler, pascal}};
use proc_macro2::{TokenStream, TokenTree};

pub fn line_col_to_byte(text: &str, line: usize, col: usize) -> usize {
    let start: usize = text.split_inclusive('\n').take(line.saturating_sub(1)).map(str::len).sum();
    let start = start.min(text.len());
    text[start..].char_indices().nth(col).map_or(text.len(), |(i, _)| start + i)
}

fn parse(text: &str) -> Result<syn::File> {
    syn::parse_file(text).map_err(|e| format!("line {}: {e}", e.span().start().line))
}

pub fn find_handler(text: &str, symbol: &str) -> Result<Option<usize>> {
    let file = parse(text)?;
    Ok(file.items.iter().find_map(|i| match i {
        syn::Item::Fn(f) if f.sig.ident == symbol => {
            let open = f.block.brace_token.span.open().end();
            let at = line_col_to_byte(text, open.line, open.column);
            let rest = &text[at..];
            let skip = if rest.starts_with("\r\n") { 2 } else if rest.starts_with('\n') { 1 } else { 0 };
            let indent = rest[skip..].len() - rest[skip..].trim_start_matches([' ', '\t']).len();
            Some(at + skip + if skip > 0 { indent } else { 0 })
        }
        _ => None,
    }))
}

pub fn stub(form: &str, h: &Handler, crlf: bool) -> String {
    let ev = event_type(&h.signature);
    let s = format!("\npub(crate) fn {}(\n    ui: &{form}Ui,\n    state: &mut {form}State,\n    _event: {ev},\n) {{\n    \n}}\n", h.symbol, form = pascal(form));
    if crlf { s.replace('\n', "\r\n") } else { s }
}

pub fn insert_handler(text: &str, form: &str, h: &Handler) -> Result<(String, usize, String)> {
    if let Some(at) = find_handler(text, &h.symbol)? {
        return Ok((text.into(), at, String::new()));
    }
    let crlf = text.contains("\r\n");
    let mut added = stub(form, h, crlf);
    if !text.is_empty() && !text.ends_with('\n') {
        added.insert_str(0, if crlf { "\r\n" } else { "\n" });
    }
    let out = format!("{text}{added}");
    let at = find_handler(&out, &h.symbol)?.ok_or("could not locate inserted handler")?;
    Ok((out, at, added))
}

fn walk(ts: TokenStream, old: &str, out: &mut Vec<(usize, usize)>) {
    let toks: Vec<TokenTree> = ts.into_iter().collect();
    for i in 0..toks.len() {
        match &toks[i] {
            TokenTree::Group(g) => walk(g.stream(), old, out),
            TokenTree::Ident(id) if i >= 2 && id == old => {
                if matches!(&toks[i - 1], TokenTree::Punct(p) if p.as_char() == '.') && matches!(&toks[i - 2], TokenTree::Ident(u) if u == "ui") {
                    let s = id.span().start();
                    out.push((s.line, s.column));
                }
            }
            _ => {}
        }
    }
}

pub fn rename_field(text: &str, old: &str, new: &str) -> Result<(String, usize)> {
    let ts: TokenStream = text.parse().map_err(|_| "source does not tokenize; rename references manually".to_string())?;
    let mut hits = vec![];
    walk(ts, old, &mut hits);
    let mut at: Vec<usize> = hits.iter().map(|&(l, c)| line_col_to_byte(text, l, c)).collect();
    at.sort_unstable();
    let mut out = text.to_string();
    for &i in at.iter().rev() {
        out.replace_range(i..i + old.len(), new);
    }
    Ok((out, at.len()))
}
