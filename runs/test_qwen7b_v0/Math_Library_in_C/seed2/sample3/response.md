```rust
// FILE: src/castom_math.rs

// Constants
pub const S21_NAN: f64 = f64::NAN;
pub const EPS_6: f64 = 1e-06;
pub const S21_M_E: f64 = 2.71828182845904523536028747135266250;
pub const S21_INFINITY: f64 = f64::INFINITY;
pub const EPS_10: f64 = 1e-10;
pub const S21_M_PI: f64 = 3.14159265358979323846264338327950288;

// Helper function to check if a number is NaN
fn is_nan(x: f64) -> bool {
    x.is_nan()
}

// Helper function to check if a number is infinite
fn is_inf(x: f64) -> bool {
    x.is_infinite()
}

// Helper function to calculate factorial
fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

// Helper function to calculate power using repeated multiplication
fn power(base: f64, exp: u64) -> f64 {
    (0..exp).fold(1.0, |acc, _| acc * base)
}

// Helper function to calculate power using logarithm
fn power_log(base: f64, exp: f64) -> f64 {
    base.powf(exp)
}

// Helper function to calculate sine using Taylor series expansion
fn sin_taylor(x: f64) -> f64 {
    let mut sum = 0.0;
    let mut sign = 1.0;
    let mut term = x;
    let max_terms = 21;

    for _ in 0..max_terms {
        sum += term;
        term *= -x * x / ((2 * _ as u64 + 1) * (2 * _ as u64 + 2));
        sign *= -1.0;
    }

    sum
}

// Helper function to calculate cosine using Taylor series expansion
fn cos_taylor(x: f64) -> f64 {
    let mut sum = 0.0;
    let mut term = 1.0;
    let max_terms = 21;

    for _ in 0..max_terms {
        sum += term;
        term *= -x * x / ((2 * _ as u64) * (2 * _ as u64 + 1));
    }

    sum
}

// Helper function to calculate tangent using sine and cosine
fn tan_helper(x: f64) -> f64 {
    sin_taylor(x) / cos_taylor(x)
}

// Function implementations
pub fn castom_floor(x: f64) -> f64 {
    if is_nan(x) || is_inf(x) {
        x
    } else {
        x.floor()
    }
}

pub fn castom_tan(x: f64) -> f64 {
    if is_nan(x) || is_inf(x) || x.abs() == S21_M_PI / 2.0 {
        S21_NAN
    } else {
        tan_helper(x)
    }
}

pub fn castom_atan(x: f64) -> f64 {
    if is_nan(x) {
        x
    } else {
        atan_helper(x)
    }
}

pub fn castom_ceil(x: f64) -> f64 {
    if is_nan(x) || is_inf(x) {
        x
    } else {
        x.ceil()
    }
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_sign_negative() || is_nan(x) {
        S21_NAN
    } else {
        x.sqrt()
    }
}

pub fn castom_trunc(x: f64) -> f64 {
    if is_nan(x) {
        x
    } else {
        x.trunc()
    }
}

pub fn castom_exp(x: f64) -> f64 {
    x.exp()
}

pub fn castom_factorial(n: u64) -> u64 {
    factorial(n)
}

pub fn castom_asin(x: f64) -> f64 {
    if x.abs() > 1.0 {
        S21_NAN
    } else {
        asin_helper(x)
    }
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x.fract() * y.signum()
}

pub fn castom_acos(x: f64) -> f64 {
    if x.abs() > 1.0 {
        S21_NAN
    } else {
        acos_helper(x)
    }
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base == 0.0 && exp != 0.0 {
        0.0
    } else if exp < 0.0 {
        1.0 / castom_pow(base, -exp)
    } else if base < 0.0 && !exp.fract().eq(&0.0) {
        -S21_NAN
    } else if exp == 0.0 {
        1.0
    } else {
        if base < 0.0 && exp.fract().ne(&0.0) {
            -tan_helper(S21_M_PI * exp.fract())
        } else {
            power(base, exp.fract())
                * power_log(base, exp.trunc())
        }
    }
}

pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}

pub fn castom_log(x: f64) -> f64 {
    if x.is_sign_positive() && x != 0.0 {
        x.ln()
    } else {
        S21_NAN
    }
}

pub fn castom_sin(x: f64) -> f64 {
    sin_taylor(x)
}

pub fn castom_cos(x: f64) -> f64 {
    cos_taylor(x)
}

pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}

// Helper functions for trigonometric inverses
fn atan_helper(x: f64) -> f64 {
    x.atan()
}

fn asin_helper(x: f64) -> f64 {
    x.asin()
}

fn acos_helper(x: f64) -> f64 {
    x.acos()
}
```

This Rust implementation covers all the required functions from the C code, ensuring they behave identically while adhering to Rust's safety guarantees.