//! Public API and edge-case tests for the standalone `Sparkline` component.

use plainui::components::Sparkline as ComponentSparkline;
use plainui::data::sparkline::Sparkline as DataSparkline;
use plainui::prelude::*;
use plainui::theme::{Density, Theme};

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

#[test]
fn sparkline_is_exported_from_prelude_components_data_and_charts() {
    let from_prelude = Sparkline::new([1.0, 2.0, 3.0]);
    let from_components = ComponentSparkline::from_slice(&[1.0, 2.0, 3.0]);
    let from_data = DataSparkline::from_iter([1.0, 2.0, 3.0]);
    let from_charts = plainui::charts::Sparkline::new(vec![1.0, 2.0, 3.0]);

    assert_eq!(
        from_prelude.accessible_summary(),
        from_components.accessible_summary()
    );
    assert_eq!(
        from_data.accessible_summary(),
        from_charts.accessible_summary()
    );
}

#[test]
fn sparkline_handles_empty_and_zero_bounds_without_panic() {
    let theme = Theme::dark();
    let empty = Sparkline::new(Vec::new());
    assert_eq!(empty.accessible_summary(), "Sparkline: no data.");

    let geom = empty.geometry(0.0, 0.0, &theme);
    assert_eq!(geom.points.len(), 0);
    assert_eq!(geom.bars.len(), 0);
    assert_eq!(geom.baseline_y, None);
}

#[test]
fn sparkline_baseline_expands_domain_and_positions_accurately() {
    let theme = Theme::light();
    // Values in [10, 20], explicit baseline at 0 -> domain expands to [0, 20].
    let spark = Sparkline::from_slice(&[10.0, 20.0])
        .baseline_value(0.0)
        .line();
    let geom = spark.geometry(100.0, 40.0, &theme);
    assert_eq!(geom.domain, (0.0, 20.0));
    assert!(geom.baseline_y.is_some());
    assert_eq!(geom.points.len(), 2);
    if let (Some(by), Some(&first), Some(&last)) =
        (geom.baseline_y, geom.points.first(), geom.points.last())
    {
        // 10.0 is halfway between 0.0 (baseline) and 20.0 (top).
        assert!(approx_eq(first.normalized_y, 0.5));
        assert!(approx_eq(last.normalized_y, 1.0));
        assert!(by > first.y && first.y > last.y);
    }
}

#[test]
fn sparkline_value_domain_normalizes_inverted_bounds() {
    let theme = Theme::dark();
    let spark = Sparkline::from_slice(&[50.0, 75.0]).value_domain(100.0, 0.0);
    let geom = spark.geometry(100.0, 40.0, &theme);
    assert_eq!(geom.domain, (0.0, 100.0));
    assert!(approx_eq(geom.points[0].normalized_y, 0.5));
    assert!(approx_eq(geom.points[1].normalized_y, 0.75));
}

#[test]
fn sparkline_handles_large_finite_values_without_overflow() {
    let values = [1e308, 1e308, 1e308];
    let metrics = SparklineMetrics::from_values(&values);
    assert_eq!(metrics.len(), 3);
    assert!(metrics.mean.is_some_and(f64::is_finite));
    assert!(metrics.median.is_some_and(f64::is_finite));
    assert!(metrics.is_constant());
    assert_eq!(metrics.trend, SparklineTrend::Flat);
}

#[test]
fn sparkline_negative_only_bar_series_hangs_from_zero() {
    let theme = Theme::dark();
    let spark = Sparkline::from_slice(&[-4.0, -12.0, -8.0]).bar();
    let geom = spark.geometry(90.0, 30.0, &theme);
    assert_eq!(geom.domain, (-12.0, 0.0));
    assert_eq!(geom.bars.len(), 3);
    for bar in &geom.bars {
        assert!(approx_eq(bar.y, geom.zero_y));
        assert!(bar.height > 0.0);
    }
    assert!(geom.bars[1].height > geom.bars[2].height);
    assert!(geom.bars[2].height > geom.bars[0].height);
}

#[test]
fn sparkline_density_override_takes_precedence_over_theme_density() {
    let theme = Theme::dark().with_density(Density::Comfortable);
    let default_spark = Sparkline::from_slice(&[1.0, 2.0, 3.0]);
    let compact_spark = Sparkline::from_slice(&[1.0, 2.0, 3.0]).density(Density::Compact);
    let spacious_spark = Sparkline::from_slice(&[1.0, 2.0, 3.0]).density(Density::Spacious);

    let (dw, dh) = default_spark.resolved_dimensions(&theme);
    let (cw, ch) = compact_spark.resolved_dimensions(&theme);
    let (sw, sh) = spacious_spark.resolved_dimensions(&theme);

    assert!(cw < dw && dw < sw);
    assert!(ch < dh && dh < sh);
}

#[test]
fn sparkline_accessible_summary_covers_falling_and_flat_trends() {
    let falling = Sparkline::from_slice(&[40.0, 32.0, 18.0]).accessible_label("Errors");
    assert_eq!(
        falling.accessible_summary(),
        "Errors: 3 points, trend falling, start 40, end 18, min 18, max 40."
    );

    let flat = Sparkline::from_slice(&[10.0, 20.0, 10.0]).accessible_label("Memory");
    assert_eq!(
        flat.accessible_summary(),
        "Memory: 3 points, trend flat, start 10, end 10, min 10, max 20."
    );

    let cleaned = Sparkline::from_slice(&[f64::NAN, 7.25, f64::INFINITY]).accessible_label("Temp");
    assert_eq!(cleaned.accessible_summary(), "Temp: 1 point, value 7.25.");
}
