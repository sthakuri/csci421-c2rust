### FILE: src/castom_math.rs

```rust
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

// Helper function to calculate factorial
fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

// Helper function to calculate power using recursion
fn power(base: f64, exp: f64) -> f64 {
    if exp == 0.0 {
        1.0
    } else {
        let half_power = power(base, exp / 2.0);
        half_power * half_power * match exp.fract() {
            0.5 => base,
            _ => 1.0,
        }
    }
}

// Helper function to calculate log using the natural logarithm approximation
fn log(x: f64) -> f64 {
    if x <= 0.0 {
        S21_NAN
    } else {
        let mut n = 0;
        let mut val = x;
        while val >= S21_M_E {
            val /= S21_M_E;
            n += 1;
        }
        n as f64 + log(val * S21_M_E)
    }
}

// Function Implementations
pub fn castom_floor(x: f64) -> f64 {
    if is_nan(x) || x.is_infinite() {
        x
    } else {
        x.floor()
    }
}

pub fn castom_tan(x: f64) -> f64 {
    if is_nan(x) || x.is_infinite() {
        S21_NAN
    } else {
        x.tan()
    }
}

pub fn castom_atan(x: f64) -> f64 {
    if is_nan(x) {
        S21_NAN
    } else {
        x.atan()
    }
}

pub fn castom_ceil(x: f64) -> f64 {
    if is_nan(x) || x.is_infinite() {
        x
    } else {
        x.ceil()
    }
}

pub fn castom_sqrt(x: f64) -> f64 {
    if is_nan(x) || x < 0.0 {
        S21_NAN
    } else {
        x.sqrt()
    }
}

pub fn castom_trunc(x: f64) -> f64 {
    if is_nan(x) {
        S21_NAN
    } else {
        x.trunc()
    }
}

pub fn castom_exp(x: f64) -> f64 {
    if is_nan(x) {
        S21_NAN
    } else {
        power(S21_M_E, x)
    }
}

pub fn castom_factorial(n: u64) -> u64 {
    factorial(n)
}

pub fn castom_asin(x: f64) -> f64 {
    if x.abs() > 1.0 {
        S21_NAN
    } else {
        x.asin()
    }
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    if is_nan(x) || is_nan(y) || y == 0.0 {
        S21_NAN
    } else {
        x % y
    }
}

pub fn castom_acos(x: f64) -> f64 {
    if x.abs() > 1.0 {
        S21_NAN
    } else {
        S21_M_PI / 2.0 - x.asin()
    }
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if is_nan(base) || is_nan(exp) {
        S21_NAN
    } else if base == 0.0 && exp != 0.0 {
        0.0
    } else if exp < 0.0 {
        1.0 / power(base, -exp)
    } else if base < 0.0 && exp.fract() != 0.0 {
        -S21_NAN
    } else {
        power(base, exp)
    }
}

pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}

pub fn castom_log(x: f64) -> f64 {
    if x <= 0.0 {
        S21_NAN
    } else {
        x.ln()
    }
}

pub fn castom_sin(x: f64) -> f64 {
    if is_nan(x) {
        S21_NAN
    } else {
        x.sin()
    }
}

pub fn castom_cos(x: f64) -> f64 {
    if is_nan(x) {
        S21_NAN
    } else {
        x.cos()
    }
}

pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}
```

This Rust implementation follows the rules provided and translates the behavior of the original C code as closely as possible. Each function has been implemented to match the behavior of the corresponding C function.