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
    if x >= f64::MAX || x <= f64::MIN || !x.is_finite() {
        x
    } else {
        x.floor()
    }
}

pub fn castom_tan(x: f64) -> f64 {
    let x_mod_pi = x % S21_M_PI;
    if x_mod_pi == 0.0 || x_mod_pi == S21_M_PI {
        0.0
    } else if x_mod_pi.abs() == S21_M_PI / 2.0 {
        S21_INFINITY
    } else {
        castom_sin(x) / castom_cos(x)
    }
}

pub fn castom_atan(x: f64) -> f64 {
    castom_asin(x / castom_sqrt(1.0 + x * x))
}

pub fn castom_ceil(x: f64) -> f64 {
    if x >= f64::MAX || x <= f64::MIN || !x.is_finite() {
        x
    } else {
        x.ceil()
    }
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x != x || x < 0.0 {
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
        castom_floor(x)
    } else {
        castom_ceil(x)
    }
}

pub fn castom_exp(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut cur = 1.0;
    let mut n = 1.0;

    while cur.abs() > EPS_10 {
        sum += cur * (x / n);
        cur *= x / n;
        n += 1.0;
    }

    sum
}

pub fn castom_factorial(n: u64) -> u64 {
    (1..=n).product()
}

pub fn castom_asin(x: f64) -> f64 {
    if x < -1.0 || x > 1.0 {
        S21_NAN
    } else if x == 1.0 {
        S21_M_PI / 2.0
    } else if x == -1.0 {
        -S21_M_PI / 2.0
    } else {
        let mut term = x;
        let mut sum = term;
        let mut k = 1.0;
        x *= x;
        while term.abs() > EPS_10 {
            k += 2.0;
            term *= x * k / (k + 1.0);
            sum += term / (k + 2.0);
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
    if base == 0.0 && exp != 0.0 {
        0.0
    } else if exp < 0.0 {
        castom_pow(1.0 / base, -exp)
    } else if base < 0.0 && exp.fract() != 0.0 {
        S21_NAN
    } else if exp == 0.0 {
        1.0
    } else {
        let flag = if base < 0.0 && exp.fract() == 0.0 && exp as i64 % 2 != 0 { -1.0 } else { 1.0 };
        let base = base.abs();
        let integer_part = base.powf(exp.trunc());
        let fractional_part = castom_exp(exp.fract() * castom_log(base));
        flag * integer_part * fractional_part
    }
}

pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}

pub fn castom_log(x: f64) -> f64 {
    if x <= 0.0 {
        S21_NAN
    } else {
        let mut a = 0;
        let mut b = 0.0;
        let mut c = if x < 1.0 { 1.0 / x } else { x };
        while (c /= S21_M_E) > 1.0 {
            a += 1;
        }
        c = 1.0 / (c * S21_M_E - 1.0);
        c = c + c + 1.0;
        let f = c * c;
        let mut d = 1;
        c /= 2.0;
        loop {
            let e = b;
            b += 1.0 / (d as f64 * c);
            if (b - e).abs() < EPS_10 {
                break;
            }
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
    let x_mod_2pi = x % (2.0 * S21_M_PI);
    let mut sum = 0.0;
    for i in 0..=20 {
        let mut fa = 1.0;
        let mut pow = 1.0;
        for j in 1..=(2 * i + 1) {
            fa *= j as f64;
            pow *= x_mod_2pi;
        }
        sum += ((if i % 2 != 0 { -1.0 } else { 1.0 }) / fa) * pow;
    }
    sum
}

pub fn castom_cos(x: f64) -> f64 {
    let x_mod_2pi = x % (2.0 * S21_M_PI);
    let mut t_s = 0.0;
    let mut last = 1.0;
    let mut k = 1.0;
    while last.abs() > EPS_10 {
        t_s += last;
        last *= -x_mod_2pi * x_mod_2pi / (2.0 * k - 1.0) / (2.0 * k);
        k += 1.0;
    }
    t_s
}

pub fn castom_fabs(x: f64) -> f64 {
    x.abs()
}
```

This Rust translation of the C code uses the standard library functions where appropriate to ensure safety and correctness without using `unsafe`. Each function is implemented to match the behavior of its C counterpart as closely as possible.