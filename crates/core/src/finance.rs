//! Money is always integer cents.

/// Percentage of the allocation used, to two decimals; `None` without an allocation.
pub fn utilization_percent(spent_cents: i64, allocated_cents: i64) -> Option<f64> {
    (allocated_cents > 0).then(|| (spent_cents as f64 / allocated_cents as f64 * 10_000.0).round() / 100.0)
}

/// Labour cost for a number of minutes, rounded half up to the cent.
pub fn labor_cost_cents(minutes: i32, hourly_rate_cents: i64) -> Option<i64> {
    i64::from(minutes).checked_mul(hourly_rate_cents)?.checked_add(30).map(|v| v / 60)
}

pub fn line_cost_cents(quantity: i64, unit_cost_cents: i64) -> Option<i64> {
    quantity.checked_mul(unit_cost_cents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utilization() {
        assert_eq!(utilization_percent(2_500, 10_000), Some(25.0));
        assert_eq!(utilization_percent(1, 3), Some(33.33));
        assert_eq!(utilization_percent(150, 100), Some(150.0));
        assert_eq!(utilization_percent(10, 0), None);
    }

    #[test]
    fn labor_and_material_costs() {
        assert_eq!(labor_cost_cents(90, 2_000), Some(3_000));
        assert_eq!(labor_cost_cents(1, 100), Some(2));
        assert_eq!(line_cost_cents(4, 250), Some(1_000));
        assert_eq!(line_cost_cents(i64::MAX, 2), None);
    }
}
