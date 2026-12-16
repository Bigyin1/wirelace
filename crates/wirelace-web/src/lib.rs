//! Single-file formatter for the documentation site's dedicated Web Worker.

use wirelace_fmt::Options;
use wirelace_parse::SyntaxTree;

// The CLI owns the project schema. Reuse its in-memory preset resolver without
// bringing filesystem discovery, globs or the native CLI into the browser.
#[path = "../../cli/src/presets.rs"]
mod presets;

fn render(source: String, options: Options) -> Result<String, String> {
    let tree = SyntaxTree::parse("input.sv", source);
    if let Some(error) = tree.diagnostics().first() {
        return Err(format!(
            "{}: {}",
            tree.line_col(error.at.start),
            error.message
        ));
    }
    wirelace_fmt::format(&tree, &options)
        .map_err(|error| format!("{}: {error}", tree.line_col(error.offset)))
}

// The worker owns one instance and makes synchronous calls. It fills the
// input after prepare(), then copies the result before the next prepare().
// Rust retains ownership of both allocations across the JS boundary.
thread_local! {
    static BUFFER: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare(size: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|buf| {
        buf.resize(size, 0);
        buf.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn run(profile: u32) -> i32 {
    use presets::Profile::*;
    let profile = match profile {
        0 => None,
        1 => Some(Wirelace),
        2 => Some(Lowrisc),
        3 => Some(Preserve),
        4 => Some(Compact),
        _ => return 0,
    };
    BUFFER.with_borrow_mut(|buf| {
        let options = presets::defaults(profile)
            .and_then(|table| table.try_into().map_err(std::io::Error::other))
            .expect("built-in profile");
        let source = String::from_utf8(std::mem::take(buf)).expect("UTF-8 from TextEncoder");
        let (text, sign) = match render(source, options) {
            Ok(output) => (output, 1),
            Err(error) => (error, -1),
        };
        *buf = text.into_bytes();
        sign * buf.len() as i32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn result_ptr() -> *const u8 {
    BUFFER.with_borrow(|buf| buf.as_ptr())
}

// Each byte describes one UTF-16 code unit in a browser textarea. A comment
// or string can contain non-ASCII text, including surrogate pairs.
fn colors(source: &str) -> Vec<u8> {
    use wirelace_syntax::SyntaxKind::*;

    let mut result = Vec::with_capacity(source.len());
    for token in wirelace_syntax::tokenize(source) {
        let color = match token.kind {
            LINE_COMMENT | BLOCK_COMMENT => 1,
            STRING_LITERAL => 2,
            INT_LITERAL
            | INT_BASE
            | BASED_LITERAL
            | UNBASED_UNSIZED_LITERAL
            | REAL_LITERAL
            | TIME_LITERAL => 3,
            TICK_IDENT | MACRO_PASTE => 4,
            SYSTEM_IDENT => 5,
            kind if kind.is_keyword() => 6,
            L_PAREN | R_PAREN | L_BRACK | R_BRACK | L_BRACE | R_BRACE | SEMICOLON | COMMA | DOT => {
                0
            }
            kind if kind.punctuation_text().is_some() => 7,
            _ => 0,
        };
        let units = token.text(source).encode_utf16().count();
        result.extend(std::iter::repeat_n(color, units));
    }
    result
}

#[unsafe(no_mangle)]
pub extern "C" fn highlight() -> usize {
    BUFFER.with_borrow_mut(|buf| {
        *buf = colors(std::str::from_utf8(buf).expect("UTF-8 from TextEncoder"));
        buf.len()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexical_classes_follow_utf16_offsets() {
        let input = r#"// μ🙂
module test; `CHECK($bits(8'hfe), "// string"); endmodule"#;
        let output = colors(input);
        assert_eq!(output.len(), input.encode_utf16().count());
        for (text, class) in [
            ("// μ🙂", 1),
            ("\"// string\"", 2),
            ("8'hfe", 3),
            ("`CHECK", 4),
            ("$bits", 5),
            ("endmodule", 6),
        ] {
            let at = input[..input.find(text).unwrap()].encode_utf16().count();
            assert!(
                output[at..at + text.encode_utf16().count()]
                    .iter()
                    .all(|&id| id == class)
            );
        }
    }

    #[test]
    fn report_invalid_input_and_reuse_worker() {
        BUFFER.with_borrow_mut(|buf| *buf = b"module unfinished;".to_vec());
        assert!(run(1) < 0);
        for id in 0..=4 {
            let input = "module m;assign a=b;endmodule";
            prepare(input.len());
            BUFFER.with_borrow_mut(|buf| buf.copy_from_slice(input.as_bytes()));
            assert!(run(id) > 0);
            let first = BUFFER.with_borrow(Clone::clone);
            assert!(run(id) > 0);
            BUFFER.with_borrow(|buf| assert_eq!(&first, buf));
        }
    }
}
