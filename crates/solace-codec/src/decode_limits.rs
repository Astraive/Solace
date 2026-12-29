//! Shared checked logical and framing counters for a single decode. Values
//! reuse the accepted portable and core limit owners; no second profile.
use crate::{
    decode_error::{DecodeError, DecodeLimit},
    encode::PortableLimit,
    strict_json::Span,
};
use solace_core::public_errors::{PublicLimit, PublicReason};
type Result<T> = std::result::Result<T, DecodeError>;

pub(crate) fn add(total: &mut usize, amount: usize, limit: DecodeLimit) -> Result<()> {
    *total = total
        .checked_add(amount)
        .filter(|n| *n <= limit.maximum())
        .ok_or_else(|| DecodeError::quota(limit))?;
    Ok(())
}
pub(crate) const fn core_limit(limit: PublicLimit) -> DecodeLimit {
    DecodeLimit::Core(limit)
}
pub(crate) const fn portable_limit(limit: PortableLimit) -> DecodeLimit {
    DecodeLimit::Portable(limit)
}
pub(crate) fn claim_reference(total: &mut usize) -> Result<()> {
    *total = total
        .checked_add(1)
        .filter(|n| *n <= PublicLimit::BlockCount.maximum() as usize)
        .ok_or_else(|| DecodeError::core(PublicReason::InvalidParent))?;
    Ok(())
}
#[derive(Default)]
pub(crate) struct Budget {
    pub(crate) references: usize,
    pub(crate) text: usize,
    pub(crate) properties: usize,
    pub(crate) runs: usize,
    pub(crate) opaque: usize,
}
// Complete logical local and aggregate charges precede decoded allocation.
pub(crate) struct Meter<'a> {
    local: usize,
    local_limit: DecodeLimit,
    total: &'a mut usize,
    total_limit: DecodeLimit,
}
impl<'a> Meter<'a> {
    pub(crate) fn new(
        local_limit: DecodeLimit,
        total: &'a mut usize,
        total_limit: DecodeLimit,
    ) -> Self {
        Self {
            local: 0,
            local_limit,
            total,
            total_limit,
        }
    }
    fn remaining(&self) -> (usize, DecodeLimit) {
        let local = self.local_limit.maximum().saturating_sub(self.local);
        let aggregate = self.total_limit.maximum().saturating_sub(*self.total);
        if local <= aggregate {
            (local, self.local_limit)
        } else {
            (aggregate, self.total_limit)
        }
    }
    pub(crate) fn minimum(&self, n: usize) -> Result<()> {
        let (remaining, limit) = self.remaining();
        if n > remaining {
            Err(DecodeError::quota(limit))
        } else {
            Ok(())
        }
    }
    pub(crate) fn charge(&mut self, n: usize) -> Result<()> {
        self.minimum(n)?;
        add(&mut self.local, n, self.local_limit)?;
        add(self.total, n, self.total_limit)
    }
    // Key/string overhead is charged before a bounded scalar measurement.
    // Once the known tighter local/aggregate budget is crossed, stop without
    // fully measuring or allocating the remaining string.
    pub(crate) fn scalar_string(&mut self, span: Span<'_>) -> Result<String> {
        self.charge(1)?;
        let (maximum, limit) = self.remaining();
        let overflow = DecodeError::quota(limit);
        let size = span.string_len_bounded(maximum, overflow)?;
        self.charge(size)?;
        span.string(size, overflow)
    }
}

/// Size the exact scalar text against both current budgets before owning
/// decoded text or creating RichText. The first proven reached bound wins.
pub(crate) fn measure_text(span: Span<'_>, total: &mut usize) -> Result<usize> {
    let local = core_limit(PublicLimit::BlockTextBytes);
    let aggregate = core_limit(PublicLimit::DocumentTextBytes);
    let remaining = aggregate.maximum().saturating_sub(*total);
    let (maximum, limit) = if local.maximum() <= remaining {
        (local.maximum(), local)
    } else {
        (remaining, aggregate)
    };
    let size = span.string_len_bounded(maximum, DecodeError::quota(limit))?;
    add(total, size, aggregate)?;
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strict_json::lex;

    #[test]
    fn text_sizing_respects_remaining_aggregate_before_materialization() {
        let mut total = PublicLimit::DocumentTextBytes.maximum() as usize - 2;
        let before = total;
        let span = lex(br#""abc""#).unwrap();
        assert_eq!(
            measure_text(span, &mut total),
            Err(DecodeError::core_limit(PublicLimit::DocumentTextBytes))
        );
        assert_eq!(total, before);
        let span = lex(br#""ab""#).unwrap();
        assert_eq!(measure_text(span, &mut total), Ok(2));
        assert_eq!(total, PublicLimit::DocumentTextBytes.maximum() as usize);
    }
}
