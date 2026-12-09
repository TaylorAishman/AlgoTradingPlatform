//! The alpha operators of S149 (Arch 6.5, D-148). Series are oldest first; every window ends at
//! the last value, the signal date. A window longer than the series gives `None`.

/// The last `d` values of `x`; `None` for `d == 0` or a window longer than the series.
fn window(x: &[f64], d: usize) -> Option<&[f64]> {
    if d == 0 || d > x.len() {
        return None;
    }
    x.get(x.len() - d..)
}

/// The value `d` steps before the last (S149-D19); `delay(x, 0)` is the last value.
pub fn delay(x: &[f64], d: usize) -> Option<f64> {
    let last = x.len().checked_sub(1)?;
    let index = last.checked_sub(d)?;
    x.get(index).copied()
}

/// The last value minus `delay(x, d)` (S149-D23).
pub fn delta(x: &[f64], d: usize) -> Option<f64> {
    let last = x.last().copied()?;
    let before = delay(x, d)?;
    Some(last - before)
}

/// The sum of the last `d` values (S149-D35).
pub fn sum(x: &[f64], d: usize) -> Option<f64> {
    window(x, d).map(|w| w.iter().sum())
}

/// The least of the last `d` values (S149-D28).
pub fn ts_min(x: &[f64], d: usize) -> Option<f64> {
    window(x, d)?.iter().copied().reduce(f64::min)
}

/// The greatest of the last `d` values (S149-D29).
pub fn ts_max(x: &[f64], d: usize) -> Option<f64> {
    window(x, d)?.iter().copied().reduce(f64::max)
}

/// The Pearson correlation of the last `d` values of `x` and `y` (S149-D20). `None` when either
/// window is longer than its series or is constant.
pub fn correlation(x: &[f64], y: &[f64], d: usize) -> Option<f64> {
    let wx = window(x, d)?;
    let wy = window(y, d)?;
    let x_constant = wx.iter().all(|v| Some(v) == wx.first());
    let y_constant = wy.iter().all(|v| Some(v) == wy.first());
    if x_constant || y_constant {
        return None;
    }
    let n = f64::from(u32::try_from(d).ok()?);
    let mean_x = wx.iter().sum::<f64>() / n;
    let mean_y = wy.iter().sum::<f64>() / n;
    let sxy: f64 = wx
        .iter()
        .zip(wy)
        .map(|(a, b)| (a - mean_x) * (b - mean_y))
        .sum();
    let sxx: f64 = wx.iter().map(|a| (a - mean_x) * (a - mean_x)).sum();
    let syy: f64 = wy.iter().map(|b| (b - mean_y) * (b - mean_y)).sum();
    let denom = (sxx * syy).sqrt();
    if denom > 0.0 {
        Some(sxy / denom)
    } else {
        None
    }
}

/// -1, 0 or 1 by the sign of `x` (S149-D17); NaN gives NaN.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else if x == 0.0 {
        0.0
    } else {
        f64::NAN
    }
}

/// The close-to-close return of the last close over the one before (S149-I02).
pub fn returns(close: &[f64]) -> Option<f64> {
    let last = delay(close, 0)?;
    let before = delay(close, 1)?;
    Some((last - before) / before)
}
