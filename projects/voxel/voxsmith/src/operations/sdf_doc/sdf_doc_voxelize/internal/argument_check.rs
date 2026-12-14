use std::{fmt::Display, result::Result as StdResult};
use ty_math::TyVector2F64;

/// The share of a bound that a value may pass it by. Sums and differences of
/// meters round off within it.
const ROUNDING: f64 = 1e-9;

/// Checks one call's arguments. Each error reads `<call> <argument> must be
/// <expectation>, not <value>`.
#[derive(Clone, Copy, Debug)]
pub struct ArgumentCheck<'a> {
    call: &'a str,
}

impl<'a> ArgumentCheck<'a> {
    /// The check of the call `call`.
    pub fn new(call: &'a str) -> Self {
        Self { call }
    }

    /// The error that `argument` reads `value` where it has to meet
    /// `expectation`.
    pub fn fail(&self, argument: &str, expectation: &str, value: impl Display) -> String {
        format!(
            "{} {argument} must be {expectation}, not {value}",
            self.call
        )
    }

    /// Errors unless `holds`.
    pub fn expect(
        &self,
        holds: bool,
        argument: &str,
        expectation: &str,
        value: impl Display,
    ) -> StdResult<(), String> {
        if holds {
            Ok(())
        } else {
            Err(self.fail(argument, expectation, value))
        }
    }

    /// Errors unless `value` reads above zero.
    pub fn above_zero(&self, argument: &str, value: f64) -> StdResult<(), String> {
        self.expect(value > 0.0, argument, "above zero", value)
    }

    /// Errors unless every component of `value` reads above zero.
    pub fn each_above_zero(&self, argument: &str, value: &[f64]) -> StdResult<(), String> {
        self.expect(
            value.iter().all(|component| *component > 0.0),
            argument,
            "above zero on each axis",
            Self::listed(value),
        )
    }

    /// Errors when a component of `value` reads zero.
    pub fn each_nonzero(&self, argument: &str, value: &[f64]) -> StdResult<(), String> {
        self.expect(
            value.iter().all(|component| *component != 0.0),
            argument,
            "nonzero on each axis",
            Self::listed(value),
        )
    }

    /// Errors unless `value` reads zero or more.
    pub fn at_least_zero(&self, argument: &str, value: f64) -> StdResult<(), String> {
        self.expect(value >= 0.0, argument, "zero or more", value)
    }

    /// Errors unless `value` reads at least the bound `least` that `expectation`
    /// describes. `value` may fall short of `least` by up to `ROUNDING` times
    /// `least`.
    pub fn at_least(
        &self,
        argument: &str,
        value: f64,
        least: f64,
        expectation: &str,
    ) -> StdResult<(), String> {
        self.expect(
            least - value <= least.abs() * ROUNDING,
            argument,
            expectation,
            value,
        )
    }

    /// Errors unless `value` reads at most the bound `most` that `expectation`
    /// describes. `value` may pass `most` by up to `ROUNDING` times `most`.
    pub fn at_most(
        &self,
        argument: &str,
        value: f64,
        most: f64,
        expectation: &str,
    ) -> StdResult<(), String> {
        self.expect(
            value - most <= most.abs() * ROUNDING,
            argument,
            expectation,
            value,
        )
    }

    /// Errors unless `value` reads zero or more and at most `most`, the bound
    /// that `bound` names.
    pub fn up_to(
        &self,
        argument: &str,
        value: f64,
        most: f64,
        bound: &str,
    ) -> StdResult<(), String> {
        self.at_least_zero(argument, value)?;
        self.at_most(
            argument,
            value,
            most,
            &format!("at most {bound}, {}", Self::shown(most)),
        )
    }

    /// Rounds `bound` to the nanometer so an expectation prints without the
    /// round-off of its sums.
    pub fn shown(bound: f64) -> f64 {
        (bound * 1e9).round() / 1e9
    }

    /// Errors unless `value` reads at least `least`.
    pub fn count_at_least(&self, argument: &str, value: u32, least: u32) -> StdResult<(), String> {
        self.expect(
            value >= least,
            argument,
            &format!("at least {least}"),
            value,
        )
    }

    /// Errors unless `to` passes `from`.
    pub fn range(&self, from: f64, to: f64) -> StdResult<(), String> {
        self.expect(to > from, "to", &format!("past from {from}"), to)
    }

    /// Errors unless `to` differs from `from`.
    pub fn ends_apart(&self, from: f64, to: f64) -> StdResult<(), String> {
        self.expect(to != from, "to", &format!("other than from {from}"), to)
    }

    /// Errors unless `max` sits apart from `min` on each axis.
    pub fn opposite_corners(&self, min: &[f64], max: &[f64]) -> StdResult<(), String> {
        self.expect(
            min.iter().zip(max).all(|(min, max)| min != max),
            "max",
            &format!("apart from min {} on each axis", Self::listed(min)),
            Self::listed(max),
        )
    }

    /// Errors unless `max` passes `min` on each axis of the plane.
    pub fn corners2d(&self, min: TyVector2F64, max: TyVector2F64) -> StdResult<(), String> {
        self.expect(
            max.cmpgt(min).all(),
            "max",
            &format!("past min {} on each axis", Self::listed(&min.to_array())),
            Self::listed(&max.to_array()),
        )
    }

    /// Errors unless `count` is at least `least`.
    pub fn count(&self, argument: &str, count: usize, least: usize) -> StdResult<(), String> {
        self.expect(
            count >= least,
            argument,
            &format!("a list of at least {least}"),
            format!("a list of {count}"),
        )
    }

    /// `values` as the TypeScript API writes a list.
    pub fn listed<T: ToString>(values: &[T]) -> String {
        let values: Vec<String> = values.iter().map(T::to_string).collect();
        format!("[{}]", values.join(", "))
    }
}
