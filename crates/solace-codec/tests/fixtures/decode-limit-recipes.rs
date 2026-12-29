//! Independent synthetic native test input-byte writer. This is deliberately
//! not a Solace encoder/decoder, and is never called by product code.

use std::io::{self, Write};

const TOKEN: &str = "example.limit@1";
const MIB: usize = 1 << 20;

fn repeated(out: &mut impl Write, byte: u8, mut count: usize) -> io::Result<()> {
    let buffer = [byte; 8192];
    while count > 0 {
        let n = count.min(buffer.len());
        out.write_all(&buffer[..n])?;
        count -= n;
    }
    Ok(())
}
fn root_ids(out: &mut impl Write, kind: char, count: usize) -> io::Result<()> {
    for i in 0..count {
        if i != 0 {
            write!(out, ",")?;
        }
        write!(out, "\"{kind}{i}\"")?;
    }
    Ok(())
}
fn start_header(
    out: &mut impl Write,
    root_kind: char,
    roots: usize,
    identity_size: Option<usize>,
    features: usize,
    limit_token: bool,
) -> io::Result<()> {
    write!(
        out,
        "{{\"format\":\"solace.document\",\"formatVersion\":1,\"encoding\":\"utf8-json\",\"schema\":{{\"id\":\"solace.review-core\",\"version\":1}},\"validationProfile\":\"core-validation-v1\",\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"documentId\":\""
    )?;
    if let Some(size) = identity_size {
        repeated(out, b'x', size)?;
    } else {
        write!(out, "doc-limit")?;
    }
    write!(out, "\",\"requiredFeatures\":[],\"optionalFeatures\":[")?;
    // Header spelling is pinned exactly by the independent Python oracle.
    if limit_token {
        assert_eq!(features, 0);
        write!(out, "\"{TOKEN}\"")?;
    } else {
        for i in 0..features {
            if i != 0 {
                write!(out, ",")?;
            }
            write!(out, "\"example.f{i}@1\"")?;
        }
    }
    write!(out, "],\"rootChildIds\":[")?;
    root_ids(out, root_kind, roots)?;
    write!(out, "]")
}
fn open_blocks(out: &mut impl Write) -> io::Result<()> {
    write!(out, ",\"blocks\":[")
}
fn close_blocks(out: &mut impl Write) -> io::Result<()> {
    write!(out, "]}}")
}
fn bag_string(out: &mut impl Write, charge: usize) -> io::Result<()> {
    let payload = charge
        .checked_sub(3 + TOKEN.len())
        .expect("trusted fixture charge");
    write!(out, ",\"extensionData\":{{\"{TOKEN}\":\"")?;
    repeated(out, b'x', payload)?;
    write!(out, "\"}}")
}
fn paragraph(
    out: &mut impl Write,
    id: usize,
    text_size: usize,
    run_count: usize,
    bag: Option<usize>,
) -> io::Result<()> {
    write!(
        out,
        "{{\"blockId\":\"P{id}\",\"type\":\"paragraph\",\"properties\":{{}},\"childIds\":[],\"text\":\""
    )?;
    repeated(out, if run_count == 0 { b'x' } else { b'a' }, text_size)?;
    write!(out, "\",\"markRuns\":[")?;
    for i in 0..run_count {
        if i != 0 {
            write!(out, ",")?;
        }
        let next = i + 1;
        let mark = if i % 2 == 0 { "bold" } else { "emphasis" };
        write!(
            out,
            "{{\"startByte\":{i},\"endByte\":{next},\"marks\":[\"{mark}\"]}}"
        )?;
    }
    write!(out, "]")?;
    if let Some(charge) = bag {
        bag_string(out, charge)?;
    }
    write!(out, "}}")
}
fn empty_known(out: &mut impl Write) -> io::Result<()> {
    start_header(out, 'P', 0, None, 0, false)?;
    open_blocks(out)?;
    close_blocks(out)
}
pub fn write_case(out: &mut impl Write, kind: &str, above: bool) -> io::Result<()> {
    let extra = usize::from(above);
    match kind {
        "portable-envelope-bytes" => {
            let mut prefix = Vec::new();
            empty_known(&mut prefix)?;
            let n = 128 * MIB + extra - prefix.len();
            out.write_all(&prefix)?;
            repeated(out, b' ', n)
        }
        "block-count" => {
            let n = 100_000 + extra;
            start_header(out, 'P', n, None, 0, false)?;
            open_blocks(out)?;
            for i in 0..n {
                if i != 0 {
                    write!(out, ",")?;
                }
                paragraph(out, i, 0, 0, None)?;
            }
            close_blocks(out)
        }
        "portable-mark-runs" => {
            let n = 262_144 + extra;
            start_header(out, 'P', 1, None, 0, false)?;
            open_blocks(out)?;
            paragraph(out, 0, n, n, None)?;
            close_blocks(out)
        }
        "portable-extension-total-bytes" => {
            start_header(out, 'P', 128, None, 0, true)?;
            if above {
                write!(out, ",\"extensionData\":{{\"{TOKEN}\":null}}")?;
            }
            open_blocks(out)?;
            for i in 0..128 {
                if i != 0 {
                    write!(out, ",")?;
                }
                let charge = if i == 127 && above {
                    65_536 - (3 + TOKEN.len()) + 1
                } else {
                    65_536
                };
                paragraph(out, i, 0, 0, Some(charge))?;
            }
            close_blocks(out)
        }
        "document-text-bytes" => {
            let n = 64 + extra;
            start_header(out, 'P', n, None, 0, false)?;
            open_blocks(out)?;
            for i in 0..n {
                if i != 0 {
                    write!(out, ",")?;
                }
                paragraph(out, i, if i < 64 { MIB } else { 1 }, 0, None)?;
            }
            close_blocks(out)
        }
        "tree-depth" => {
            let depth = 128 + extra;
            start_header(out, 'G', 1, None, 0, false)?;
            open_blocks(out)?;
            for i in 0..depth {
                if i != 0 {
                    write!(out, ",")?;
                }
                write!(
                    out,
                    "{{\"blockId\":\"G{i}\",\"type\":\"group\",\"properties\":{{}},\"childIds\":["
                )?;
                if i + 1 < depth {
                    write!(out, "\"G{}\"", i + 1)?;
                }
                write!(out, "]}}")?;
            }
            close_blocks(out)
        }
        "portable-json-depth" => {
            start_header(out, 'P', 0, None, 0, true)?;
            write!(out, ",\"extensionData\":{{\"{TOKEN}\":")?;
            let arrays = 48 + extra - 2;
            repeated(out, b'[', arrays)?;
            write!(out, "null")?;
            repeated(out, b']', arrays)?;
            write!(out, "}}")?;
            open_blocks(out)?;
            close_blocks(out)
        }
        "portable-extension-bag-bytes" => {
            start_header(out, 'P', 0, None, 0, true)?;
            bag_string(out, 65_536 + extra)?;
            open_blocks(out)?;
            close_blocks(out)
        }
        "block-text-bytes" => {
            start_header(out, 'P', 1, None, 0, false)?;
            open_blocks(out)?;
            paragraph(out, 0, MIB + extra, 0, None)?;
            close_blocks(out)
        }
        "portable-identity-bytes" => {
            start_header(out, 'P', 0, Some(256 + extra), 0, false)?;
            open_blocks(out)?;
            close_blocks(out)
        }
        "portable-features" => {
            start_header(out, 'P', 0, None, 256 + extra, false)?;
            open_blocks(out)?;
            close_blocks(out)
        }
        _ => panic!("unrecognized trusted recipe"),
    }
}
