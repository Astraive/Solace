//! Small bounded byte writer for CODEC001's JCS-compatible known fields.
//! No generic JSON map, floating point, normalization or arbitrary value
//! serialization is exposed. Later opaque handling must explicitly qualify
//! canonical value/UTF-16 key ordering; this only writes checked tokens.
use crate::encode::{EncodeError, PortableLimit};

pub(crate) struct CanonicalWriter {
    used: usize,
    maximum: usize,
    output: Option<Vec<u8>>,
}

impl CanonicalWriter {
    pub(crate) fn measure(maximum: usize) -> Self {
        Self {
            used: 0,
            maximum,
            output: None,
        }
    }
    pub(crate) fn output(measured: usize, maximum: usize) -> Result<Self, EncodeError> {
        if measured > maximum {
            return Err(EncodeError::Limit(PortableLimit::EnvelopeBytes));
        }
        let mut output = Vec::new();
        output
            .try_reserve_exact(measured)
            .map_err(|_| EncodeError::OutputUnavailable)?;
        // On emission, never grow beyond the proven exact pre-measured size.
        Ok(Self {
            used: 0,
            maximum: measured,
            output: Some(output),
        })
    }
    pub(crate) fn len(&self) -> usize {
        self.used
    }
    pub(crate) fn raw(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        let Some(next) = self
            .used
            .checked_add(bytes.len())
            .filter(|&size| size <= self.maximum)
        else {
            return Err(EncodeError::Limit(PortableLimit::EnvelopeBytes));
        };
        if let Some(out) = &mut self.output {
            out.extend_from_slice(bytes);
        }
        self.used = next;
        Ok(())
    }
    /// Scalar strings have valid Rust UTF-8. Escape only RFC8785-prescribed
    /// ASCII control bytes, quote and backslash; retain other exact bytes.
    /// Write contiguous unescaped runs rather than allocate string copies.
    pub(crate) fn string(&mut self, value: &str) -> Result<(), EncodeError> {
        self.raw(b"\"")?;
        let bytes = value.as_bytes();
        let mut start = 0;
        for (index, &byte) in bytes.iter().enumerate() {
            let escaped: &[u8] = match byte {
                b'"' => br#"\""#,
                b'\\' => br"\\",
                8 => br"\b",
                9 => br"\t",
                10 => br"\n",
                12 => br"\f",
                13 => br"\r",
                0..=31 => {
                    const HEX: &[u8; 16] = b"0123456789abcdef";
                    let token = [
                        b'\\',
                        b'u',
                        b'0',
                        b'0',
                        HEX[(byte >> 4) as usize],
                        HEX[(byte & 15) as usize],
                    ];
                    self.raw(&bytes[start..index])?;
                    self.raw(&token)?;
                    start = index + 1;
                    continue;
                }
                _ => continue,
            };
            self.raw(&bytes[start..index])?;
            self.raw(escaped)?;
            start = index + 1;
        }
        self.raw(&bytes[start..])?;
        self.raw(b"\"")
    }
    /// Known unsigned bounded numbers only; no environment-dependent format.
    pub(crate) fn unsigned(&mut self, mut n: usize) -> Result<(), EncodeError> {
        let mut buf = [0u8; 20];
        let mut at = buf.len();
        loop {
            at -= 1;
            buf[at] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        self.raw(&buf[at..])
    }
    pub(crate) fn finish(self) -> Result<Vec<u8>, EncodeError> {
        let Some(output) = self.output else {
            return Err(EncodeError::OutputUnavailable);
        };
        if self.used != self.maximum || output.len() != self.used {
            return Err(EncodeError::OutputUnavailable);
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writer_counts_actual_escaped_utf8_and_refuses_one_byte_over() {
        let input = "\0é\n\"";
        let expected = b"\"\\u0000\xc3\xa9\\n\\\"\"";
        let mut measure = CanonicalWriter::measure(expected.len());
        measure.string(input).unwrap();
        assert_eq!(measure.len(), expected.len());
        let mut emit = CanonicalWriter::output(measure.len(), expected.len()).unwrap();
        emit.string(input).unwrap();
        assert_eq!(emit.finish().unwrap(), expected);
        let mut short = CanonicalWriter::measure(expected.len() - 1);
        assert_eq!(
            short.string(input),
            Err(EncodeError::Limit(PortableLimit::EnvelopeBytes))
        );
        assert!(matches!(
            CanonicalWriter::output(expected.len(), expected.len() - 1),
            Err(EncodeError::Limit(PortableLimit::EnvelopeBytes))
        ));
    }
}
