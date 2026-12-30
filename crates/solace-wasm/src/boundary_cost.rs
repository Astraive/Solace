//! Off-default verification-only observation of existing owner calls.
//! Numeric samples contain no document bytes, IDs, handles or pointers.
//! The product profile does not compile this module.
use std::cell::RefCell;

const MAX_INTERVALS: usize = 128;

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tag {
    RegistryNew = 1,
    CheckHandle = 2,
    ContextControl = 3,
    DispatchCompact = 4,
    BeginSnapshot = 5,
    TransferTotal = 6,
    TransferContext = 7,
    ReadChunk = 8,
    FinishOutput = 9,
    AdoptSnapshot = 10,
    BeginImport = 11,
    PushImportChunk = 12,
    PreviewImport = 13,
    AcceptImport = 14,
    BeginExport = 15,
    Close = 16,
    Teardown = 17,
    LiveCount = 18,
    CheckOpen = 19,
    Open = 20,
    CancelTransfer = 21,
}

struct Recorder {
    rows: [[f64; 3]; MAX_INTERVALS],
    length: usize,
    invalid: bool,
}
impl Recorder {
    const fn new() -> Self {
        Self {
            rows: [[0.0; 3]; MAX_INTERVALS],
            length: 0,
            invalid: false,
        }
    }

    fn push(&mut self, tag: Tag, start: f64, end: f64) {
        if !start.is_finite()
            || !end.is_finite()
            || start < 0.0
            || end < start
            || self.length == MAX_INTERVALS
            || (self.length != 0 && start < self.rows[self.length - 1][2])
        {
            self.invalid = true;
            return;
        }
        self.rows[self.length] = [f64::from(tag as u8), start, end];
        self.length += 1;
    }

    fn drain(&mut self) -> Result<Vec<f64>, &'static str> {
        let mut records = Vec::new();
        records
            .try_reserve_exact(3 + 3 * self.length)
            .map_err(|_| "boundary-cost-observation-unavailable")?;
        records.extend([
            1.0,
            if self.invalid { 1.0 } else { 0.0 },
            self.length as f64,
        ]);
        for row in &self.rows[..self.length] {
            records.extend_from_slice(row);
        }
        self.length = 0;
        self.invalid = false;
        Ok(records)
    }
}
thread_local! {
    static RECORDER: RefCell<Recorder> = const { RefCell::new(Recorder::new()) };
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    fn performance_now() -> f64;
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static CLOCK_ORIGIN: std::time::Instant = std::time::Instant::now();
}

/// Relative monotonic milliseconds, not a wall/calendar timestamp.
pub fn clock_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        performance_now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        CLOCK_ORIGIN.with(|origin| origin.elapsed().as_secs_f64() * 1000.0)
    }
}

/// Call the actual owner once. Failed owner results are not transformed;
/// the verifier must inspect the real result independently of probe data.
pub fn measure<T>(tag: Tag, owner: impl FnOnce() -> T) -> T {
    let start = clock_ms();
    let actual = owner();
    let end = clock_ms();
    RECORDER.with(|recorder| recorder.borrow_mut().push(tag, start, end));
    actual
}

/// Version/status/count followed by finite tag/start/end triples. Status
/// 1 means invalid or incomplete; never treat it as a zero-cost result.
pub fn drain() -> Result<Vec<f64>, &'static str> {
    RECORDER.with(|recorder| recorder.borrow_mut().drain())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn solace_boundary_cost_measurements_v1() -> Result<Vec<f64>, JsValue> {
    if !crate::bootstrap_exports::configured_identity()
        || crate::bootstrap_exports::SCOPE != "wasm011-boundary-cost-fixture-v1"
    {
        return Err(JsValue::from_str("boundary-cost-not-configured"));
    }
    drain().map_err(JsValue::from_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_calibration_rejects_bad_or_overlapping_intervals() {
        let mut recorder = Recorder::new();
        recorder.push(Tag::ReadChunk, 1.0, 2.0);
        recorder.push(Tag::FinishOutput, 1.5, 3.0);
        recorder.push(Tag::FinishOutput, f64::NAN, 3.0);
        recorder.push(Tag::FinishOutput, 4.0, 3.0);
        assert_eq!(recorder.drain().unwrap(), [1.0, 1.0, 1.0, 8.0, 1.0, 2.0]);
    }
}
