use std::io::{self, Read, Write};

/// Copies JSON bytes from `reader` to `writer`, removing whitespace that is
/// outside string literals. Object key order is preserved because the input is
/// never parsed into an unordered map.
pub fn minify_reader<R: Read, W: Write>(mut reader: R, mut writer: W) -> io::Result<u64> {
    let mut input = [0u8; 8192];
    let mut output = [0u8; 8192];
    let mut written = 0u64;
    let mut in_string = false;
    let mut escaped = false;

    loop {
        let read = reader.read(&mut input)?;
        if read == 0 {
            break;
        }

        let mut out_len = 0usize;
        for &byte in &input[..read] {
            if in_string {
                output[out_len] = byte;
                out_len += 1;

                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
            } else {
                match byte {
                    b'"' => {
                        in_string = true;
                        output[out_len] = byte;
                        out_len += 1;
                    }
                    b' ' | b'\n' | b'\r' | b'\t' => {}
                    _ => {
                        output[out_len] = byte;
                        out_len += 1;
                    }
                }
            }

            if out_len == output.len() {
                writer.write_all(&output)?;
                written += out_len as u64;
                out_len = 0;
            }
        }

        if out_len > 0 {
            writer.write_all(&output[..out_len])?;
            written += out_len as u64;
        }
    }

    if in_string {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unterminated JSON string",
        ));
    }

    writer.flush()?;
    Ok(written)
}

/// Convenience wrapper for byte slices and tests.
pub fn minify_bytes(input: &[u8]) -> io::Result<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len());
    let mut reader = input;
    minify_reader(&mut reader, &mut output)?;
    Ok(output)
}
