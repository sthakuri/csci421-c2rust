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
    if x.is_nan() || x == f64::MAX || x == f64::MIN {
        x
    } else {
        x.floor()
    }
}

pub fn castom_tan(x: f64) -> f64 {
    if x.is_nan() {
        S21_NAN
    } else if x.abs() == S21_M_PI / 2.0 {
        S21_INFINITY
    } else {
        castom_sin(x) / castom_cos(x)
    }
}

pub fn castom_atan(x: f64) -> f64 {
    castom_asin(x / castom_sqrt(1.0 + x * x))
}

pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x == f64::MAX || x == f64::MIN {
        x
    } else {
        x.ceil()
    }
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        S21_NAN
    } else {
        let mut sqrt = x / 2.0;
        let mut temp = 0.0;
        while sqrt != temp {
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
    let mut sum = 1.0;
    let mut cur = 1.0;
    let mut n = 1;
    while cur.abs() > EPS_10 {
        sum += cur * x / n as f64;
        cur *= x / n as f64;
        n += 1;
    }
    sum
}

pub fn castom_factorial(n: u64) -> u64 {
    (1..=n).product()
}

pub fn castom_asin(x: f64) -> f64 {
    if x.abs() > 1.0 {
        S21_NAN
    } else if x == 1.0 {
        S21_M_PI / 2.0
    } else if x == -1.0 {
        -S21_M_PI / 2.0
    } else {
        let mut term = x;
        let mut sum = term;
        let x_squared = x * x;
        for k in (1..).step_by(2) {
            term *= x_squared * k as f64 / (k as f64 + 1.0) / (k as f64 + 2.0);
            sum += term;
            if term.abs() <= EPS_10 {
                break;
            }
        }
        sum
    }
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        S21_NAN
    } else {
        x - castom_trunc(x / y) * y
    }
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
        S21_NAN
    } else if exp == 0.0 {
        1.0
    } else {
        let mut flag = 1.0;
        if base < 0.0 && (exp as i64) % 2 != 0 {
            flag = -1.0;
        }
        let mut base = if base < 0.0 { -base } else { base };
        let integer_part = base.powf(exp.trunc());
        let fractional_part = castom_exp(exp.fract() * castom_log(base));
        flag * integer_part * fractional_part
    }
}

pub fn castom_abs(x: i32) -> i32 {
    if x > 0 {
        x
    } else {
        -x
    }
}

pub fn castom_log(x: f64) -> f64 {
    if x <= 0.0 {
        S21_NAN
    } else {
        let mut a = 0;
        let mut b = 0.0;
        let mut c = if x < 1.0 { 1.0 / x } else { x };
        while c / S21_M_E > 1.0 {
            c /= S21_M_E;
            a += 1;
        }
        c = 1.0 / (c * S21_M_E - 1.0);
        c = c + c + 1.0;
        let f = c * c;
        b = 0.0;
        let mut d = 1;
        while {
            let e = b;
            b += 1.0 / (d as f64 * c);
            b - e
        }.abs() > EPS_10 {
            d += 2;
            c *= f;
        }
        if x < 1.0 {
            -(a as f64 + b)
        } else {
            a as f64 + b
        }
    }
}

pub fn castom_sin(x: f64) -> f64 {
    let x = castom_fmod(x, 2.0 * S21_M_PI);
    let mut sum = 0.0;
    let mut term = x;
    let mut sign = 1.0;
    for i in 0..=20 {
        sum += sign * term;
        sign = -sign;
        term *= x * x / ((2 * i + 3) * (2 * i + 2));
    }
    sum
}

pub fn castom_cos(x: f64) -> f64 {
    let x = castom_fmod(x, 2.0 * S21_M_PI);
    let mut sum = 0.0;
    let mut term = 1.0;
    for i in 0..=20 {
        sum += term;
        term *= -x * x / ((2 * i + 2) * (2 * i + 1));
    }
    sum
}

pub fn castom_fabs(x: f64) -> f64 {
    if x > 0.0 {
        x
    } else {
        -x
    }
}
```

This Rust code provides safe, idiomatic implementations of the C math functions specified, ensuring they match the behavior of the original C code as closely as possible without using `unsafe`. Each function is implemented according to the logic present in the C source files.