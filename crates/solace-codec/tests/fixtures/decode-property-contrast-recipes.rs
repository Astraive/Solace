//! Synthetic negative controls. At inclusive logical limit the unknown
//! property is still semantically invalid; above it quota wins.
use std::io::{self, Write};

pub fn write_case(out: &mut impl Write, kind: &str, above: bool) -> io::Result<()> {
    write!(
        out,
        "{{\"format\":\"solace.document\",\"formatVersion\":1,\"encoding\":\"utf8-json\",\"schema\":{{\"id\":\"solace.review-core\",\"version\":1}},\"validationProfile\":\"core-validation-v1\",\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"documentId\":\"doc-limit\",\"requiredFeatures\":[],\"optionalFeatures\":[],\"rootChildIds\":[\"P0\"],\"blocks\":[{{\"blockId\":\"P0\",\"type\":\"paragraph\",\"properties\":{{"
    )?;
    let extra = usize::from(above);
    match kind {
        "block-property-bytes" => {
            write!(out, "\"label\":\"")?;
            let n = 65_536 + extra - 8;
            let chunk = [b'x'; 8192];
            for _ in 0..n / chunk.len() {
                out.write_all(&chunk)?;
            }
            out.write_all(&chunk[..n % chunk.len()])?;
            write!(out, "\"")?;
        }
        "property-depth" => {
            write!(out, "\"nested\":")?;
            let n = 32 + extra - 1;
            for _ in 0..n {
                write!(out, "[")?;
            }
            write!(out, "null")?;
            for _ in 0..n {
                write!(out, "]")?;
            }
        }
        _ => panic!("unrecognized trusted property fixture"),
    }
    write!(out, "}},\"childIds\":[],\"text\":\"\",\"markRuns\":[]}}]}}")
}

/// Exact aggregate logical property charge on decoded values; none of the
/// label properties is an approved live review-core semantic property.
pub fn write_aggregate_case(out: &mut impl Write, above: bool) -> io::Result<()> {
    let n = 256 + usize::from(above);
    write!(
        out,
        "{{\"format\":\"solace.document\",\"formatVersion\":1,\"encoding\":\"utf8-json\",\"schema\":{{\"id\":\"solace.review-core\",\"version\":1}},\"validationProfile\":\"core-validation-v1\",\"segmentationProfile\":\"uax29-17.0.0-default-egc\",\"documentId\":\"doc-limit\",\"requiredFeatures\":[],\"optionalFeatures\":[],\"rootChildIds\":["
    )?;
    for i in 0..n {
        if i != 0 {
            write!(out, ",")?;
        }
        write!(out, "\"P{i}\"")?;
    }
    write!(out, "],\"blocks\":[")?;
    let chunk = [b'x'; 8192];
    for i in 0..n {
        if i != 0 {
            write!(out, ",")?;
        }
        write!(
            out,
            "{{\"blockId\":\"P{i}\",\"type\":\"paragraph\",\"properties\":{{"
        )?;
        if i < 256 {
            write!(out, "\"label\":\"")?;
            let size = 65_528;
            for _ in 0..size / chunk.len() {
                out.write_all(&chunk)?;
            }
            out.write_all(&chunk[..size % chunk.len()])?;
            write!(out, "\"")?;
        }
        write!(out, "}},\"childIds\":[],\"text\":\"\",\"markRuns\":[]}}")?;
    }
    write!(out, "]}}")
}
