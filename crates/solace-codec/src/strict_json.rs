//! Validate bounded scalar JSON before any semantic materialization. Spans
//! borrow the original immutable source; no generic document AST or input-
//! sized string/array allocation occurs in the lexical pass.
use crate::{
    decode_error::{DecodeError, DecodeFault},
    encode::PortableLimit,
};

type Result<T> = std::result::Result<T, DecodeError>;
const SAFE_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy)]
pub(crate) struct Span<'a>(&'a [u8]);
pub(crate) fn lex(input: &[u8]) -> Result<Span<'_>> {
    if input.len() > PortableLimit::EnvelopeBytes.maximum() {
        return Err(DecodeError::portable_limit(PortableLimit::EnvelopeBytes));
    }
    if input.starts_with(b"\xef\xbb\xbf") || std::str::from_utf8(input).is_err() {
        return Err(DecodeError::scalar());
    }
    let mut cursor = Cursor::new(input);
    let value = cursor.span()?;
    cursor.ws();
    if cursor.at != input.len() {
        return Err(DecodeError::field());
    }
    Ok(value)
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    Record,
    Array,
    String,
    Integer,
    Null,
    Boolean,
}
impl<'a> Span<'a> {
    /// Exact range of this actual borrowed token in its originating raw
    /// source. Fixture-only local report locator; never search/re-encode.
    #[cfg(test)]
    pub(crate) fn source_range(self, source: &[u8]) -> Option<std::ops::Range<usize>> {
        let start = (self.0.as_ptr() as usize).checked_sub(source.as_ptr() as usize)?;
        let end = start.checked_add(self.0.len())?;
        let range = start..end;
        std::ptr::eq(source.get(range.clone())?, self.0).then_some(range)
    }

    pub(crate) fn kind(self) -> Kind {
        match self.0[0] {
            b'{' => Kind::Record,
            b'[' => Kind::Array,
            b'"' => Kind::String,
            b'n' => Kind::Null,
            b't' | b'f' => Kind::Boolean,
            _ => Kind::Integer,
        }
    }
    pub(crate) fn integer(self) -> Result<i64> {
        if self.kind() != Kind::Integer {
            return Err(DecodeError::field());
        }
        parse_integer(self.0)
    }
    pub(crate) fn boolean(self) -> Result<bool> {
        match self.0 {
            b"true" => Ok(true),
            b"false" => Ok(false),
            _ => Err(DecodeError::field()),
        }
    }
    #[cfg(test)]
    pub(crate) fn string_len(self) -> Result<usize> {
        self.string_len_bounded(usize::MAX, DecodeError::field())
    }
    pub(crate) fn string_len_bounded(self, maximum: usize, overflow: DecodeError) -> Result<usize> {
        if self.kind() != Kind::String {
            return Err(DecodeError::field());
        }
        Cursor::new(self.0).string_checked(Some((maximum, overflow)), |_| Ok(()))
    }
    pub(crate) fn string(self, max: usize, overflow: DecodeError) -> Result<String> {
        let size = self.string_len_bounded(max, overflow)?;
        let mut output = String::new();
        output
            .try_reserve_exact(size)
            .map_err(|_| DecodeError::Internal(DecodeFault::Unavailable))?;
        let mut cursor = Cursor::new(self.0);
        cursor.string(|bytes| {
            let text = std::str::from_utf8(bytes).map_err(|_| DecodeError::scalar())?;
            output.push_str(text);
            Ok(())
        })?;
        Ok(output)
    }
    pub(crate) fn object(
        self,
        mut consume: impl FnMut(Span<'a>, Span<'a>) -> Result<()>,
    ) -> Result<()> {
        self.object_guarded(&mut (), |_| Ok(()), |_, key, value| consume(key, value))
    }
    // Guards are semantic budget checks on an already lexically validated
    // source. They run before scanning the next semantic entry span, not
    // before the initial bounded raw grammar pass.
    pub(crate) fn object_guarded<T>(
        self,
        state: &mut T,
        mut before: impl FnMut(&mut T) -> Result<()>,
        mut consume: impl FnMut(&mut T, Span<'a>, Span<'a>) -> Result<()>,
    ) -> Result<()> {
        if self.kind() != Kind::Record {
            return Err(DecodeError::field());
        }
        let mut cursor = Cursor::new(self.0);
        cursor.take(b'{')?;
        cursor.ws();
        if cursor.eat(b'}') {
            return Ok(());
        }
        loop {
            before(state)?;
            cursor.ws();
            let start = cursor.at;
            cursor.string(|_| Ok(()))?;
            let key = Span(&cursor.input[start..cursor.at]);
            cursor.ws();
            cursor.take(b':')?;
            let value = cursor.span()?;
            consume(state, key, value)?;
            cursor.ws();
            if cursor.eat(b'}') {
                return Ok(());
            }
            cursor.take(b',')?;
        }
    }
    pub(crate) fn array(self, mut consume: impl FnMut(Span<'a>) -> Result<()>) -> Result<()> {
        self.array_guarded(&mut (), |_| Ok(()), |_, span| consume(span))
    }
    pub(crate) fn array_guarded<T>(
        self,
        state: &mut T,
        mut before: impl FnMut(&mut T) -> Result<()>,
        mut consume: impl FnMut(&mut T, Span<'a>) -> Result<()>,
    ) -> Result<()> {
        if self.kind() != Kind::Array {
            return Err(DecodeError::field());
        }
        let mut cursor = Cursor::new(self.0);
        cursor.take(b'[')?;
        cursor.ws();
        if cursor.eat(b']') {
            return Ok(());
        }
        loop {
            before(state)?;
            consume(state, cursor.span()?)?;
            cursor.ws();
            if cursor.eat(b']') {
                return Ok(());
            }
            cursor.take(b',')?;
        }
    }
}
struct Cursor<'a> {
    input: &'a [u8],
    at: usize,
}
impl<'a> Cursor<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, at: 0 }
    }
    fn peek(&self) -> Option<u8> {
        self.input.get(self.at).copied()
    }
    fn next(&mut self) -> Result<u8> {
        let next = self.peek().ok_or_else(DecodeError::field)?;
        self.at += 1;
        Ok(next)
    }
    fn eat(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn take(&mut self, byte: u8) -> Result<()> {
        if self.eat(byte) {
            Ok(())
        } else {
            Err(DecodeError::field())
        }
    }
    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }
    fn span(&mut self) -> Result<Span<'a>> {
        self.ws();
        let start = self.at;
        self.value(0)?;
        Ok(Span(&self.input[start..self.at]))
    }
    fn value(&mut self, depth: usize) -> Result<()> {
        self.ws();
        match self.peek() {
            Some(b'{') | Some(b'[') => {
                let depth = depth + 1;
                if depth > PortableLimit::JsonDepth.maximum() {
                    return Err(DecodeError::portable_limit(PortableLimit::JsonDepth));
                }
                let record = self.eat(b'{');
                if !record {
                    self.take(b'[')?;
                }
                let close = if record { b'}' } else { b']' };
                self.ws();
                if self.eat(close) {
                    return Ok(());
                }
                loop {
                    if record {
                        self.ws();
                        self.string(|_| Ok(()))?;
                        self.ws();
                        self.take(b':')?;
                    }
                    self.value(depth)?;
                    self.ws();
                    if self.eat(close) {
                        return Ok(());
                    }
                    self.take(b',')?;
                }
            }
            Some(b'"') => self.string(|_| Ok(())),
            Some(b't') => self.token(b"true"),
            Some(b'f') => self.token(b"false"),
            Some(b'n') => self.token(b"null"),
            Some(b'-' | b'0'..=b'9') => {
                let start = self.at;
                self.eat(b'-');
                let digits_start = self.at;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.at += 1;
                    // No safe integer has more than sixteen decimal digits.
                    // Refuse a proven invalid token without scanning arbitrarily
                    // many further digits inside the bounded raw input.
                    if self.at - digits_start > 16 {
                        return Err(DecodeError::number());
                    }
                }
                if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
                    return Err(DecodeError::number());
                }
                parse_integer(&self.input[start..self.at]).map(|_| ())
            }
            _ => Err(DecodeError::field()),
        }
    }
    fn token(&mut self, token: &[u8]) -> Result<()> {
        for byte in token {
            self.take(*byte)?;
        }
        Ok(())
    }
    fn hex(&mut self) -> Result<u16> {
        let mut code = 0u16;
        for _ in 0..4 {
            let digit = match self.next()? {
                b'0'..=b'9' => self.input[self.at - 1] - b'0',
                b'a'..=b'f' => self.input[self.at - 1] - b'a' + 10,
                b'A'..=b'F' => self.input[self.at - 1] - b'A' + 10,
                _ => return Err(DecodeError::scalar()),
            };
            code = code * 16 + u16::from(digit);
        }
        Ok(code)
    }
    fn escaped_scalar(&mut self) -> Result<char> {
        let first = self.hex()?;
        let scalar = match first {
            0xd800..=0xdbff => {
                if !self.eat(b'\\') || !self.eat(b'u') {
                    return Err(DecodeError::scalar());
                }
                let second = self.hex()?;
                if !(0xdc00..=0xdfff).contains(&second) {
                    return Err(DecodeError::scalar());
                }
                0x1_0000 + ((u32::from(first) - 0xd800) << 10) + u32::from(second) - 0xdc00
            }
            0xdc00..=0xdfff => return Err(DecodeError::scalar()),
            _ => u32::from(first),
        };
        char::from_u32(scalar).ok_or_else(DecodeError::scalar)
    }
    // All spans originate from global UTF-8 validation. Raw regions end only
    // at ASCII quote/escape/control bytes, so delivered chunks are scalar-safe.
    fn string(&mut self, emit: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
        self.string_checked(None, emit).map(|_| ())
    }
    fn string_checked(
        &mut self,
        bound: Option<(usize, DecodeError)>,
        mut emit: impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<usize> {
        self.take(b'"')?;
        let mut start = self.at;
        let mut decoded = 0usize;
        let mut charge = |n: usize| -> Result<()> {
            decoded = decoded.checked_add(n).ok_or_else(DecodeError::field)?;
            if let Some((maximum, overflow)) = bound
                && decoded > maximum
            {
                return Err(overflow);
            }
            Ok(())
        };
        loop {
            let byte = self.next()?;
            match byte {
                b'"' => {
                    emit(&self.input[start..self.at - 1])?;
                    return Ok(decoded);
                }
                b'\\' => {
                    emit(&self.input[start..self.at - 1])?;
                    let scalar = match self.next()? {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.escaped_scalar()?,
                        _ => return Err(DecodeError::field()),
                    };
                    let mut buf = [0; 4];
                    let bytes = scalar.encode_utf8(&mut buf).as_bytes();
                    charge(bytes.len())?;
                    emit(bytes)?;
                    start = self.at;
                }
                0..=31 => return Err(DecodeError::field()),
                _ => charge(1)?,
            }
        }
    }
}
fn parse_integer(token: &[u8]) -> Result<i64> {
    let negative = token.first() == Some(&b'-');
    let digits = if negative { &token[1..] } else { token };
    if digits.is_empty()
        || (digits[0] == b'0' && (negative || digits.len() > 1))
        || digits.len() > 16
    {
        return Err(DecodeError::number());
    }
    let mut value = 0i64;
    for byte in digits {
        if !byte.is_ascii_digit() {
            return Err(DecodeError::number());
        }
        value = value * 10 + i64::from(byte - b'0');
        if value > SAFE_INTEGER {
            return Err(DecodeError::number());
        }
    }
    Ok(if negative { -value } else { value })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_scalar_string_measurement_and_escaped_pair() {
        let span = lex(br#""\uD83D\uDE00\u0000e\u0301\/""#).unwrap();
        let exact = "😀\0e\u{301}/";
        assert_eq!(span.string_len().unwrap(), exact.len());
        assert_eq!(
            span.string(exact.len(), DecodeError::field()).unwrap(),
            exact
        );
        assert_eq!(
            span.string(exact.len() - 1, DecodeError::field()),
            Err(DecodeError::field())
        );
    }
    #[test]
    fn integer_grammar_never_rounds_or_coerces() {
        for n in [-9_007_199_254_740_991i64, 0, 9_007_199_254_740_991] {
            assert_eq!(lex(n.to_string().as_bytes()).unwrap().integer().unwrap(), n);
        }
        for input in [
            "9007199254740992",
            "-9007199254740992",
            "-0",
            "01",
            "1e0",
            "1.0",
            "999999999999999999999999999999999999",
        ] {
            assert!(matches!(lex(input.as_bytes()), Err(error) if error == DecodeError::number()));
        }
    }
}

#[cfg(test)]
mod preflight_controls {
    use super::*;
    #[test]
    fn guard_precedes_next_semantic_array_span() {
        let span = Span(b"[not-json]");
        let mut count = 0;
        let quota = DecodeError::portable_limit(PortableLimit::Features);
        let result = span.array_guarded(
            &mut count,
            |n| {
                *n += 1;
                Err(quota)
            },
            |_, _| panic!("must not inspect an over-limit semantic span"),
        );
        assert_eq!(result, Err(quota));
        assert_eq!(count, 1);
    }
    #[test]
    fn bounded_string_measurement_stops_before_later_unlexed_error() {
        let span = Span(br#""abcd\q""#);
        let quota = DecodeError::portable_limit(PortableLimit::IdentityBytes);
        assert_eq!(span.string_len_bounded(3, quota), Err(quota));
    }
}
