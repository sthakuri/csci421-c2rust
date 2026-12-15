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
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    let mut truncated = x.trunc();
    if x.fract() > 0.0 {
        truncated += 1.0;
    }
    truncated
}

pub fn castom_tan(x: f64) -> f64 {
    match x {
        _ if x.is_nan() => f64::NAN,
        _ if x.is_infinite() => f64::NAN,
        _ if x.abs() > S21_M_PI / 2.0 => f64::NAN,
        x => {
            let pi_over_4 = S21_M_PI / 4.0;
            let pi_over_3 = S21_M_PI / 3.0;
            let pi_over_2 = S21_M_PI / 2.0;
            let three_pi_over_2 = 3.0 * S21_M_PI / 2.0;
            let two_pi = 2.0 * S21_M_PI;

            let x_normalized = x % two_pi;
            let abs_x_normalized = x_normalized.abs();

            if abs_x_normalized < pi_over_4 {
                x.tan()
            } else if abs_x_normalized < pi_over_3 {
                1.0 / x_normalized.sin()
            } else if abs_x_normalized < pi_over_2 {
                1.0
            } else if abs_x_normalized < three_pi_over_2 {
                -1.0 / x_normalized.sin()
            } else {
                -1.0
            }
        }
    }
}

pub fn castom_atan(x: f64) -> f64 {
    if x.is_nan() => f64::NAN,
    _ if x.is_infinite() => if x > 0.0 { S21_M_PI / 2.0 } else { -S21_M_PI / 2.0 },
    _ => {
        let pi_over_4 = S21_M_PI / 4.0;
        let one_over_x = 1.0 / x;
        let mut sum = x;
        let mut term = x * x;
        let mut sign = -1.0;

        loop {
            term *= -one_over_x * one_over_x;
            let new_term = term * (2.0 * sign / (2.0 + 2.0 * sign));
            if new_term.abs() <= EPS_10 {
                break;
            }
            sum += new_term;
            sign += 1.0;
        }

        sum
    }
}

pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    let mut truncated = x.trunc();
    if x.fract() < 0.0 {
        truncated -= 1.0;
    }
    truncated
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_nan() || x.is_sign_negative() {
        return f64::NAN;
    }
    if x.is_zero() {
        return 0.0;
    }

    let mut sqrt = x / 2.0;
    let mut temp = 0.0;

    while (sqrt - temp).abs() > EPS_10 {
        temp = sqrt;
        sqrt = (x / temp + temp) / 2.0;
    }

    sqrt
}

pub fn castom_trunc(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    let mut truncated = x.trunc();
    if x.fract() < 0.0 {
        truncated -= 1.0;
    } else {
        truncated += 1.0;
    }
    truncated
}

pub fn castom_exp(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut cur = 1.0;
    let mut n = 1;

    while cur.abs() > EPS_10 {
        cur *= x / n as f64;
        sum += cur;
        n += 1;
    }

    sum
}

pub fn castom_factorial(n: u64) -> u64 {
    (1..=n).product()
}

pub fn castom_asin(x: f64) -> f64 {
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if x.is_zero() {
        return 0.0;
    }

    let mut sum = x;
    let mut term = x * x;
    let mut sign = -1.0;

    loop {
        term *= -x * x;
        let new_term = term * (sign / (2.0 + 2.0 * sign));
        if new_term.abs() <= EPS_10 {
            break;
        }
        sum += new_term;
        sign += 1.0;
    }

    sum
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    if y.is_zero() {
        return f64::NAN;
    }
    let quotient = x / y;
    let truncated_quotient = quotient.trunc();
    x - truncated_quotient * y
}

pub fn castom_acos(x: f64) -> f64 {
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if x.is_zero() {
        return S21_M_PI / 2.0;
    }

    S21_M_PI / 2.0 - castom_asin(x)
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base.is_nan() || exp.is_nan() {
        return f64::NAN;
    }
    if base.is_zero() {
        return if exp.is_zero() { f64::NAN } else { 0.0 };
    }
    if exp.is_infinite() {
        return if base.abs() > 1.0 { f64::INFINITY } else { 0.0 };
    }
    if base.is_infinite() {
        return if exp.is_positive_infinity() { f64::INFINITY } else { 0.0 };
    }

    let mut result = 1.0;
    let mut exponent = exp;
    let mut base_abs = base.abs();

    while exponent.abs() > EPS_10 {
        if exponent.fract() >= 0.5 {
            result *= base_abs;
            exponent -= 1.0;
        }
        base_abs *= base_abs;
        exponent *= 0.5;
    }

    if exp.is_negative() {
        1.0 / result
    } else {
        result
    }
}

pub fn castom_abs(x: i32) -> i32 {
    if x >= 0 {
        x
    } else {
        -x
    }
}

pub fn castom_log(x: f64) -> f64 {
    if x.is_nan() || x.is_le(0.0) {
        return f64::NAN;
    }
    if x == 1.0 {
        return 0.0;
    }

    let mut a = 0;
    let mut b = 0.0;
    let mut c = 0.0;
    let mut d = 0;
    let mut e = 0.0;
    let mut f = 0.0;

    if x < 1.0 {
        a = (x.recip().log(S21_M_E)).floor() as u32;
        x = x.recip();
    }

    c = x;
    while c >= S21_M_E {
        c /= S21_M_E;
        a += 1;
    }

    f = c + c + 1.0;
    e = f * f;
    b = 0.0;

    while e > 0.0 {
        b += 1.0 / (d * e);
        e = b + b + 1.0;
        d += 2;
        f *= e;
    }

    a as f64 + b
}

pub fn castom_sin(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return f64::NAN;
    }

    let x_normalized = x % (2.0 * S21_M_PI);
    let abs_x_normalized = x_normalized.abs();

    if abs_x_normalized < S21_M_PI / 4.0 {
        x_normalized.sin()
    } else if abs_x_normalized < S21_M_PI / 2.0 {
        (S21_M_PI / 2.0 - x_normalized).cos()
    } else if abs_x_normalized < 3.0 * S21_M_PI / 4.0 {
        -(x_normalized - S21_M_PI).sin()
    } else {
        -(S21_M_PI / 2.0 - (x_normalized - S21_M_PI)).cos()
    }
}

pub fn castom_cos(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return f64::NAN;
    }

    let x_normalized = x % (2.0 * S21_M_PI);
    let abs_x_normalized = x_normalized.abs();

    if abs_x_normalized < S21_M_PI / 4.0 {
        x_normalized.cos()
    } else if abs_x_normalized < S21_M_PI / 2.0 {
        -(S21_M_PI / 2.0 - x_normalized).sin()
    } else if abs_x_normalized < 3.0 * S21_M_PI / 4.0 {
        -(x_normalized - S21_M_PI).cos()
    } else {
        (S21_M_PI / 2.0 - (x_normalized - S21_M_PI)).sin()
    }
}

pub fn castom_fabs(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    x.abs()
}
```