//! Shader text as it ships: the files are written with their reasons in
//! comments, and a page should not download those.

/// Whether a line of WGSL is a comment for the reader alone. `// INSPECT`
/// marks a line the inspection's shaders switch on, and stays.
pub const fn remark(line: &[u8]) -> bool {
    match line.trim_ascii().split_first_chunk() {
        Some((b"//", text)) => !matches!(
            text,
            [b' ', b'I', b'N', b'S', b'P', b'E', b'C', b'T', b' ', ..]
        ),
        _ => false,
    }
}

/// `source` without its remarks, and how long that is; with an `N` of 0, the
/// length alone.
pub const fn shipped<const N: usize>(source: &str) -> ([u8; N], usize) {
    let (mut out, mut length) = ([0; N], 0);
    let mut rest = source.as_bytes();
    while !rest.is_empty() {
        let mut end = 0;
        while end < rest.len() && rest[end] != b'\n' {
            end += 1;
        }
        let (line, after) = rest.split_at(if end < rest.len() { end + 1 } else { end });
        if !remark(line) {
            if N > 0 {
                let (_, free) = out.split_at_mut(length);
                free.split_at_mut(line.len()).0.copy_from_slice(line);
            }
            length += line.len();
        }
        rest = after;
    }
    (out, length)
}

/// The text of WGSL files, one after the other, without its remarks: only
/// what is left is in the program.
#[macro_export]
macro_rules! wgsl {
    ($($path:literal),+ $(,)?) => {{
        const SOURCE: &str = concat!($(include_str!($path)),+);
        const LENGTH: usize = $crate::shipped::shipped::<0>(SOURCE).1;
        const TEXT: &str = match ::core::str::from_utf8(
            &$crate::shipped::shipped::<LENGTH>(SOURCE).0,
        ) {
            Ok(text) => text,
            Err(_) => panic!("a line of WGSL ends inside a character"),
        };
        TEXT
    }};
}

#[cfg(test)]
mod tests {
    use super::shipped;

    #[test]
    fn only_remarks_go() {
        const SOURCE: &str =
            "// why\nlet a = 1 / 2; // half ×\n  /// doc\n//\n    // INSPECT b();\n\nc();";
        const LENGTH: usize = shipped::<0>(SOURCE).1;
        let (text, _) = shipped::<LENGTH>(SOURCE);
        assert_eq!(
            std::str::from_utf8(&text).unwrap(),
            "let a = 1 / 2; // half ×\n    // INSPECT b();\n\nc();"
        );
    }
}
