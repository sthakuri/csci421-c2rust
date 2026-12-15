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
        x
    } else {
        let mut truncated = x.floor();
        if x.fract().signum() < 0.0 {
            truncated -= 1.0;
        }
        truncated
    }
}
pub fn castom_tan(x: f64) -> f64 {
    if x.fract() == 0.5 * S21_M_PI || x.fract() == 1.5 * S21_M_PI {
        S21_INFINITY
    } else if x.fract() == S21_M_PI || x.fract() == 2.0 * S21_M_PI {
        0.0
    } else {
        x.sin() / x.cos()
    }
}
pub fn castom_atan(x: f64) -> f64 {
    if x.is_nan() {
        x
    } else if x.abs() == 1.0 {
        x.signum() * S21_M_PI / 2.0
    } else {
        let mut sum = x;
        let mut term = x;
        let mut k = 1;
        loop {
            term *= x * x * k / (k + 1) / (k + 2);
            sum += term;
            if term.abs() <= EPS_10 {
                break;
            }
            k += 2;
        }
        sum
    }
}
pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        x
    } else {
        let mut truncated = x.ceil();
        if x.fract().signum() > 0.0 {
            truncated += 1.0;
        }
        truncated
    }
}
pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        S21_NAN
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
    if x.is_sign_positive() {
        x.floor()
    } else {
        x.ceil()
    }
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
    match n {
        0 | 1 => 1,
        _ => (2..=n).product(),
    }
}
pub fn castom_asin(x: f64) -> f64 {
    if x.is_nan() || x.abs() > 1.0 {
        S21_NAN
    } else if x.abs() == 1.0 {
        x.signum() * S21_M_PI / 2.0
    } else {
        let mut sum = x;
        let mut term = x;
        let mut k = 1;
        loop {
            term *= x * x * k / (k + 1) / (k + 2);
            sum += term;
            if term.abs() <= EPS_10 {
                break;
            }
            k += 2;
        }
        S21_M_PI / 2.0 - sum
    }
}
pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x.rem_euclid(y)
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
        -S21_NAN
    } else if exp == 0.0 {
        1.0
    } else {
        let mut result = 1.0;
        let mut base_abs = base.abs();
        let mut exp_int = exp as i32;
        while exp_int != 0 {
            if exp_int & 1 != 0 {
                result *= base_abs;
            }
            base_abs *= base_abs;
            exp_int >>= 1;
        }
        result * castom_exp(exp.fract() * castom_ln(base))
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
    if x.is_nan() || x <= 0.0 {
        S21_NAN
    } else if x == 1.0 {
        0.0
    } else {
        let mut a = 0;
        let mut b = 0.0;
        if x < 1.0 {
            let mut c = 1.0 / x;
            while c > 1.0 {
                a += 1;
                c /= S21_M_E;
            }
            c = 1.0 / (c * S21_M_E - 1.0);
            c = c + c + 1.0;
            let mut f = c * c;
            b = 0.0;
            let mut d = 1;
            while {
                let e = b;
                b += 1.0 / (d * c);
                b - e > EPS_10
            } {
                d += 2;
                c *= f;
            }
        } else {
            let mut c = x;
            while c >= S21_M_E {
                a += 1;
                c /= S21_M_E;
            }
            c = c * S21_M_E - 1.0;
            c = c + c + 1.0;
            let mut f = c * c;
            b = 0.0;
            let mut d = 1;
            while {
                let e = b;
                b += 1.0 / (d * c);
                b - e > EPS_10
            } {
                d += 2;
                c *= f;
            }
        }
        a as f64 + b
    }
}
pub fn castom_sin(x: f64) -> f64 {
    let x_mod = x % (2.0 * S21_M_PI);
    let mut sum = 0.0;
    let mut sign = 1.0;
    for i in 0..=20 {
        let factorial = factorial(i);
        let power = x_mod.powi(2 * i as i32 + 1);
        sum += sign * power / factorial as f64;
        sign *= -1.0;
    }
    sum
}
fn factorial(n: usize) -> usize {
    (1..=n).product()
}
pub fn castom_cos(x: f64) -> f64 {
    let x_mod = x % (2.0 * S21_M_PI);
    let mut sum = 0.0;
    let mut sign = 1.0;
    for i in 0..=20 {
        let factorial = factorial(i);
        let power = x_mod.powi(2 * i as i32);
        sum += sign * power / factorial as f64;
        sign *= -1.0;
    }
    sum
}
pub fn castom_fabs(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}
```