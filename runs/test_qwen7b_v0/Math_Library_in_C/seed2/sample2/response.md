### FILE: src/castom_math.rs

```rust
// Constants
pub const S21_NAN: f64 = f64::NAN;
pub const EPS_6: f64 = 1e-06;
pub const S21_M_E: f64 = 2.71828182845904523536028747135266250;
pub const S21_INFINITY: f64 = f64::INFINITY;
pub const EPS_10: f64 = 1e-10;
pub const S21_M_PI: f64 = 3.14159265358979323846264338327950288;

// Helper functions
fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

fn series_sum<F>(f: F, initial_value: f64, tolerance: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    let mut term = initial_value;
    let mut sum = term;
    let mut k = 1;

    loop {
        term = f(k);
        sum += term;
        k += 1;

        if term.abs() <= tolerance {
            break;
        }
    }

    sum
}

fn series_product<F>(f: F, initial_value: f64, terms: usize) -> f64
where
    F: Fn(f64) -> f64,
{
    let mut product = initial_value;

    for _ in 0..terms {
        product *= f(_ as f64);
    }

    product
}

// Function Implementations
pub fn castom_floor(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        x
    } else {
        x.floor()
    }
}

pub fn castom_tan(x: f64) -> f64 {
    match x {
        x if x == 0.0 => 0.0,
        x if x == S21_M_PI / 6 => 1.0 / f64::sqrt(3.0),
        x if x == S21_M_PI / 4 => 1.0,
        x if x == S21_M_PI / 3 => f64::sqrt(3.0),
        x if x == S21_M_PI / 2 => f64::INFINITY,
        x if x == S21_M_PI => 0.0,
        x if x == 3.0 * S21_M_PI / 2 => f64::INFINITY,
        x if x == 2.0 * S21_M_PI => 0.0,
        _ => castom_sin(x) / castom_cos(x),
    }
}

pub fn castom_atan(x: f64) -> f64 {
    let atan_series = |k| (-x.powi((2 * k + 1) as i32)).powi(k as i32) / ((2 * k + 1) as f64);
    series_sum(atan_series, x, EPS_10)
}

pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        x
    } else {
        x.ceil()
    }
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        f64::NAN
    } else {
        let mut sqrt = x / 2.0;
        let mut temp = 0.0;

        while (sqrt - temp).abs() > EPS_10 {
            temp = sqrt;
            sqrt = (x / temp + temp) / 2.0;
        }

        sqrt
    }
}

pub fn castom_trunc(x: f64) -> f64 {
    if x > 0.0 {
        x.floor()
    } else {
        x.ceil()
    }
}

pub fn castom_exp(x: f64) -> f64 {
    let exp_series = |n| ((x / n as f64).powi(n as i32)) / factorial(n);
    series_sum(exp_series, 1.0, EPS_10)
}

pub fn castom_factorial(n: u64) -> u64 {
    factorial(n)
}

pub fn castom_asin(x: f64) -> f64 {
    if x == 1.0 {
        S21_M_PI / 2.0
    } else if x == -1.0 {
        -S21_M_PI / 2.0
    } else {
        let asin_series = |k| x.powi((2 * k + 1) as i32) / ((2 * k + 1) as f64 * factorial(2 * k + 1));
        series_sum(asin_series, x, EPS_10)
    }
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x - castom_trunc(x / y) * y
}

pub fn castom_acos(x: f64) -> f64 {
    S21_M_PI / 2.0 - castom_asin(x)
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base == 0.0 && exp != 0.0 {
        0.0
    } else if exp < 0.0 {
        castom_pow(1.0 / base, -exp)
    } else if base < 0.0 && exp.fract() != 0.0 {
        -f64::NAN
    } else if exp == 0.0 {
        1.0
    } else {
        let flag = if base < 0.0 && exp.fract().round() as i32 % 2 != 0 { -1.0 } else { 1.0 };
        let base = if base < 0.0 { -base } else { base };
        let div = exp.round() as u64;
        let integer_part = series_product(
            |i| base.powi(i as i32),
            1.0,
            div as usize,
        );
        integer_part * castom_exp((exp - div as f64) * castom_ln(base)) * flag
    }
}

pub fn castom_abs(x: i32) -> i32 {
    if x < 0 {
        -x
    } else {
        x
    }
}

pub fn castom_log(x: f64) -> f64 {
    if x <= 0.0 {
        f64::NAN
    } else {
        let log_series = |n| (-1.0).powi(n as i32) * (x.powi(-(n as i32 + 1)) - 1.0) / (n as f64);
        series_sum(log_series, 1.0, EPS_10)
    }
}

pub fn castom_sin(x: f64) -> f64 {
    let sin_series = |k| x.powi((2 * k + 1) as i32).signum() / factorial(2 * k + 1);
    series_sum(sin_series, x, EPS_10)
}

pub fn castom_cos(x: f64) -> f64 {
    let cos_series = |k| x.powi((2 * k) as i32) / factorial(2 * k);
    series_sum(cos_series, 1.0, EPS_10)
}

pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}
```

This translation aims to closely replicate the behavior of the provided C code in idiomatic Rust. It avoids unsafe code and leverages Rust's powerful standard library for mathematical operations. Each function has been implemented according to the rules and specifications provided.