use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};

/// Presenters run their use cases through this, so a panic ends in a state that says what
/// happened instead of leaving the screen loading forever.
pub fn reporting_panics<T>(run: impl FnOnce() -> T) -> Result<T, ErrorReportDto> {
    catch_unwind(AssertUnwindSafe(run)).map_err(|panic| ErrorReportDto {
        kind: ErrorKindDto::Unknown,
        details: message_of(panic.as_ref()),
    })
}

fn message_of(panic: &(dyn Any + Send)) -> String {
    let literal: Option<&str> = panic.downcast_ref::<&str>().copied();

    literal
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or_default()
        .to_owned()
}
