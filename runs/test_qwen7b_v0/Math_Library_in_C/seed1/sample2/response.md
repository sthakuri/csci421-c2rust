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

fn sin_series(x: f64, terms: usize) -> f64 {
    let mut sum = 0.0;
    for i in 0..terms {
        let term = (((i * 2) + 1) as f64).powi(i as i32) * x.powi(((i * 2) + 1) as i32);
        sum += if i % 2 == 0 { term } else { -term };
    }
    sum
}

fn cos_series(x: f64, terms: usize) -> f64 {
    let mut sum = 0.0;
    for i in 0..terms {
        let term = (((i * 2) as f64).powi(i as i32) * x.powi(((i * 2) as i32)));
        sum += if i % 2 == 0 { term } else { -term };
    }
    sum
}

fn atan_series(x: f64, terms: usize) -> f64 {
    let mut sum = 0.0;
    for k in 1..=terms {
        let term = ((-1f64).powi(k as i32 - 1)) * (x.powi(2 * k - 1)) / (2 * k - 1);
        sum += term;
    }
    sum
}

fn log_series(x: f64, terms: usize) -> f64 {
    let mut sum = 0.0;
    let mut term = x - 1.0;
    for k in 1..=terms {
        let new_term = term * x.powi(-(k as i32));
        sum += new_term;
        if term.abs() < EPS_10 {
            break;
        }
        term = new_term;
    }
    sum
}

fn exp_series(x: f64, terms: usize) -> f64 {
    let mut sum = 0.0;
    let mut term = 1.0;
    for k in 1..=terms {
        let new_term = term * x / k as f64;
        sum += new_term;
        if term.abs() < EPS_10 {
            break;
        }
        term = new_term;
    }
    sum
}

fn acos_series(x: f64, terms: usize) -> f64 {
    let mut sum = S21_M_PI / 2.0;
    for k in 1..=terms {
        let term = (-1.0).powi(k as i32 - 1) * (x.powi(2 * k - 1)) / (factorial((2 * k - 1) as u64) * (2 * k));
        sum += term;
    }
    sum
}

fn asin_series(x: f64, terms: usize) -> f64 {
    let mut sum = x;
    for k in 1..=terms {
        let term = ((-1.0).powi(k as i32 - 1)) * (x.powi(2 * k - 1)) / (factorial((2 * k - 1) as u64) * (2 * k));
        sum += term;
    }
    sum
}

fn tan_series(x: f64, terms: usize) -> f64 {
    let mut sum = x;
    for k in 1..=terms {
        let term = ((-1.0).powi(k as i32 - 1)) * (x.powi(2 * k - 1)) / factorial((2 * k - 1) as u64);
        sum += term;
    }
    sum
}

// Function Implementations
pub fn castom_floor(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    x.floor()
}

pub fn castom_tan(x: f64) -> f64 {
    let terms = 10;
    if x.abs() > S21_M_PI / 2 {
        return S21_NAN;
    }
    tan_series(x, terms)
}

pub fn castom_atan(x: f64) -> f64 {
    let terms = 10;
    atan_series(x, terms)
}

pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    x.ceil()
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        return S21_NAN;
    }
    (0.0..=x).find(|&guess| guess * guess >= x).unwrap_or(S21_INFINITY)
}

pub fn castom_trunc(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    x.trunc()
}

pub fn castom_exp(x: f64) -> f64 {
    let terms = 10;
    exp_series(x, terms)
}

pub fn castom_factorial(n: u64) -> u64 {
    factorial(n)
}

pub fn castom_asin(x: f64) -> f64 {
    let terms = 10;
    if x.abs() > 1.0 {
        return S21_NAN;
    }
    asin_series(x, terms)
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x.rem_euclid(y)
}

pub fn castom_acos(x: f64) -> f64 {
    let terms = 10;
    if x.abs() > 1.0 {
        return S21_NAN;
    }
    acos_series(x, terms)
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base == 0.0 && exp != 0.0 {
        0.0
    } else if exp < 0.0 {
        castom_pow(1.0 / base, -exp)
    } else if base < 0.0 && exp.fract() != 0.0 {
        -S21_NAN
    } else if exp == 0.0 {
        1.0
    } else {
        let flag = if base < 0.0 && exp.fract().floor() as i32 % 2 != 0 { -1.0 } else { 1.0 };
        let base = if base < 0.0 { -base } else { base };
        let div = exp.fract();
        let integer_part = (0..div.floor() as u32).fold(1.0, |acc, _| acc * base);
        integer_part * castom_exp((exp - div) * castom_ln(base)) * flag
    }
}

pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}

pub fn castom_log(x: f64) -> f64 {
    let terms = 10;
    if x <= 0.0 {
        return S21_NAN;
    }
    log_series(x, terms)
}

pub fn castom_sin(x: f64) -> f64 {
    let terms = 10;
    sin_series(x, terms)
}

pub fn castom_cos(x: f64) -> f64 {
    let terms = 10;
    cos_series(x, terms)
}

pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}
```

This Rust implementation follows the rules provided and translates the functionality from the given C code into idiomatic Rust. Each function is implemented using series expansions or other appropriate numerical methods where applicable. The implementation avoids `unsafe` blocks and uses Rust's standard library functions where possible.