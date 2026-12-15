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
        let mut truncation = x.floor();
        if truncation < x {
            truncation += 1.0;
        }
        truncation
    }
}

pub fn castom_tan(x: f64) -> f64 {
    match x {
        x if x == 0.0 => 0.0,
        x if x == S21_M_PI / 6.0 => 1.0 / f64::sqrt(3.0),
        x if x == S21_M_PI / 4.0 => 1.0,
        x if x == S21_M_PI / 3.0 => f64::sqrt(3.0),
        x if x == S21_M_PI / 2.0 => f64::INFINITY,
        x if x == S21_M_PI => 0.0,
        x if x == 3.0 * S21_M_PI / 2.0 => f64::INFINITY,
        x if x == 2.0 * S21_M_PI => 0.0,
        _ => x.sin() / x.cos(),
    }
}

pub fn castom_atan(x: f64) -> f64 {
    castom_asin(x / f64::sqrt(1.0 + x * x))
}

pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        x
    } else {
        let mut truncation = x.ceil();
        if truncation > x {
            truncation -= 1.0;
        }
        truncation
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
        castom_floor(x)
    } else {
        castom_ceil(x)
    }
}

pub fn castom_exp(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut cur = 1.0;
    let mut n: u64 = 1;

    while cur.abs() > EPS_10 {
        sum += cur;
        cur *= x / (n as f64);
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
        f64::NAN
    } else if x == 1.0 {
        S21_M_PI / 2.0
    } else if x == -1.0 {
        -S21_M_PI / 2.0
    } else {
        let mut sum = x;
        let mut term = x;
        let mut k: u64 = 1;

        while term.abs() > EPS_10 {
            term *= x * k as f64 / (k + 1) as f64 / (k + 2) as f64;
            sum += term;
            k += 2;
        }

        sum
    }
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x - castom_trunc(x / y) * y
}

pub fn castom_acos(x: f64) -> f64 {
    S21_M_PI / 2.0 - castom_asin(x)
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base.is_zero() && !exp.is_zero() {
        0.0
    } else if exp.is_sign_negative() {
        castom_pow(1.0 / base, -exp)
    } else if base.is_sign_negative() && !exp.fract().is_zero() {
        f64::NAN
    } else if exp.is_zero() {
        1.0
    } else {
        let mut result = 1.0;
        let mut flag = 1.0;
        if base.is_sign_negative() && exp.fract() as i32 % 2 != 0 {
            flag = -1.0;
        }
        if base.is_sign_negative() {
            base = -base;
        }
        let div = exp as u64;
        let mut integer_part = 1.0;
        for _ in 0..div {
            integer_part *= base;
        }
        result = integer_part * castom_exp((exp - div as f64) * castom_log(base)) * flag;
        result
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
        f64::NAN
    } else {
        let mut a = 0;
        let mut b = 0.0;
        if x > 0.0 {
            let mut d = 0;
            let mut e = 0.0;
            let mut c = 0.0;
            let mut f = 0.0;
            c = if x < 1.0 { 1.0 / x } else { x };
            while c / S21_M_E > 1.0 {
                c /= S21_M_E;
                a += 1;
            }
            c = 1.0 / (c * S21_M_E - 1.0) + 1.0;
            f = c * c;
            b = 0.0;
            while {
                e = b;
                b += 1.0 / (d as f64 * c);
                b != e
            } {
                d += 2;
                c *= f;
            }
        } else {
            b = if x == 0.0 { f64::NAN } else { f64::INFINITY };
        }
        if x < 1.0 {
            -(a as f64 + b)
        } else {
            a as f64 + b
        }
    }
}

pub fn castom_sin(x: f64) -> f64 {
    let x_mod = x % (2.0 * S21_M_PI);
    let mut sum = 0.0;
    for i in 0..=20 {
        let mut fa = 1.0;
        let mut pow = 1.0;
        for j in 1..=2 * i + 1 {
            fa *= j as f64;
            pow *= x_mod;
        }
        sum += ((if i % 2 != 0 { -1.0 } else { 1.0 }) / fa) * pow;
    }
    sum
}

pub fn castom_cos(x: f64) -> f64 {
    let x_mod = x % (2.0 * S21_M_PI);
    let mut t_s = 0.0;
    let mut last = 1.0;
    for k in 1.. {
        t_s += last;
        last *= -x_mod * x_mod / (2.0 * k as f64 - 1.0) / (2.0 * k as f64);
        if last.abs() <= EPS_10 {
            break;
        }
    }
    t_s
}

pub fn castom_fabs(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}
```

These changes should address the compilation issues and make the Rust code behave as expected.