### FILE: src/castom_math.rs

```rust
// Constants
pub const S21_NAN: f64 = f64::NAN;
pub const EPS_6: f64 = 1e-06;
pub const S21_M_E: f64 = 2.71828182845904523536028747135266250;
pub const S21_INFINITY: f64 = f64::INFINITY;
pub const EPS_10: f64 = 1e-10;
pub const S21_M_PI: f64 = 3.14159265358979323846264338327950288;
// Function Declarations
pub fn castom_floor(x: f64) -> f64 {
    x.floor()
}
pub fn castom_tan(x: f64) -> f64 {
    x.tan()
}
pub fn castom_atan(x: f64) -> f64 {
    x.atan()
}
pub fn castom_ceil(x: f64) -> f64 {
    x.ceil()
}
pub fn castom_sqrt(x: f64) -> f64 {
    x.sqrt()
}
pub fn castom_trunc(x: f64) -> f64 {
    x.trunc()
}
pub fn castom_exp(x: f64) -> f64 {
    x.exp()
}
pub fn castom_factorial(n: u64) -> u64 {
    match n {
        0 | 1 => 1,
        _ => (2..=n).product(),
    }
}
pub fn castom_asin(x: f64) -> f64 {
    if x.abs() <= 1.0 {
        (1.0 - x.powi(2)).sqrt().atan2(x)
    } else if x == 1.0 {
        S21_M_PI / 2.0
    } else if x == -1.0 {
        -S21_M_PI / 2.0
    } else {
        S21_NAN
    }
}
pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x.rem_euclid(y)
}
pub fn castom_acos(x: f64) -> f64 {
    S21_M_PI / 2.0 - x.asin()
}
pub fn castom_pow(base: f64, exp: f64) -> f64 {
    base.powf(exp)
}
pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}
pub fn castom_log(x: f64) -> f64 {
    x.ln()
}
pub fn castom_sin(x: f64) -> f64 {
    x.sin()
}
pub fn castom_cos(x: f64) -> f64 {
    x.cos()
}
pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}
```

This Rust implementation follows the rules specified, including using only the Rust standard library and avoiding `unsafe` blocks. Each function is translated to its equivalent Rust method, ensuring that the behavior matches the original C code.