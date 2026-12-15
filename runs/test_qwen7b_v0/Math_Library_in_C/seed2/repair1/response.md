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
    let mut truncation = x.floor();
    if truncation < x {
        truncation += 1.0;
    }
    truncation
}

pub fn castom_tan(x: f64) -> f64 {
    if x.abs() == S21_M_PI / 2.0 {
        return S21_INFINITY;
    }
    castom_sin(x) / castom_cos(x)
}

pub fn castom_atan(x: f64) -> f64 {
    castom_asin(x / castom_sqrt(1.0 + x * x))
}

pub fn castom_ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    let mut truncation = x.ceil();
    if truncation > x {
        truncation -= 1.0;
    }
    truncation
}

pub fn castom_sqrt(x: f64) -> f64 {
    if x.is_sign_negative() || x.is_nan() {
        return S21_NAN;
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
    if x.is_nan() {
        return x;
    }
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

    while (cur.abs() > EPS_10) {
        sum += (cur *= x / n as f64);
        n += 1;
    }

    sum
}

fn factorial<T>(n: T) -> T
where
    T: std::ops::Mul<Output = T> + From<u32> + Copy + One,
{
    (1..=n).fold(T::one(), |acc, x| acc * x)
}

pub fn castom_factorial(n: u64) -> u64 {
    factorial(n)
}

pub fn castom_asin(x: f64) -> f64 {
    let term = x;
    let mut sum = if (-1.0 < x && x < 1.0) {
        term
    } else {
        return S21_NAN;
    };
    let mut x_squared = x * x;
    let mut k = 1;
    loop {
        let next_term = term * x_squared * k as f64 / (k as f64 + 1.0) / (k as f64 + 2.0);
        if next_term.abs() <= EPS_10 {
            break;
        }
        sum += next_term;
        k += 2;
    }
    S21_M_PI / 2.0 - sum
}

pub fn castom_fmod(x: f64, y: f64) -> f64 {
    x - castom_trunc(x / y) * y
}

pub fn castom_acos(x: f64) -> f64 {
    S21_M_PI / 2.0 - castom_asin(x)
}

pub fn castom_pow(base: f64, exp: f64) -> f64 {
    if base == 0.0 && exp != 0.0 {
        return 0.0;
    } else if exp < 0.0 {
        return castom_pow(1.0 / base, -exp);
    } else if base < 0.0 && exp.fract() != 0.0 {
        return -S21_NAN;
    } else if exp == 0.0 {
        return 1.0;
    } else {
        let flag = if base < 0.0 && exp.fract() as i32 % 2 != 0 { -1.0 } else { 1.0 };
        let abs_base = if base < 0.0 { -base } else { base };
        let div = exp.fract() as i32;
        let integer_part = (2..=div).map(|_| abs_base).product::<f64>();
        integer_part * castom_exp((exp - div as f64) * castom_log(abs_base)) * flag
    }
}

pub fn castom_abs(x: i32) -> i32 {
    x.abs()
}

pub fn castom_log(x: f64) -> f64 {
    if x <= 0.0 {
        return S21_NAN;
    }
    let mut a = 0;
    let mut b = 0.0;
    let mut c = 0.0;
    let mut f = 0.0;
    let mut e = 0.0;
    let mut d = 1;

    while (c / S21_M_E) > 1.0 {
        c /= S21_M_E;
        a += 1;
    }

    c = 1.0 / (c * S21_M_E - 1.0);
    c = c + c + 1.0;
    f = c * c;
    b = 0.0;

    while d > 0 {
        e = b;
        b += 1.0 / (d as f64 * c);
        if (b - e).abs() <= EPS_10 {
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

pub fn castom_sin(x: f64) -> f64 {
    let x_mod = x % (2.0 * S21_M_PI);
    let mut sum = 0.0;
    for i in 0..=20 {
        let factorial = factorial(i * 2 + 1) as f64;
        let power = x_mod.powi(i * 2 + 1);
        sum += if i % 2 == 0 { power } else { -power } / factorial;
    }
    sum
}

pub fn castom_cos(x: f64) -> f64 {
    let x_mod = x % (2.0 * S21_M_PI);
    let mut sum = 0.0;
    for k in 0..=20 {
        let factorial = factorial(k * 2) as f64;
        let power = x_mod.powi(k * 2);
        sum += power / factorial;
    }
    sum
}

pub fn castom_fabs(x: f64) -> f64 {
    if x.is_sign_negative() {
        -x
    } else {
        x
    }
}
```

### FILE: src/lib.rs
```rust
mod castom_math;

#[cfg(test)]
mod tests {
    use super::castom_math::*;

    #[test]
    fn test_castom_abs() {
        assert_eq!(castom_abs(-5), 5);
        assert_eq!(castom_abs(5), 5);
    }

    #[test]
    fn test_castom_acos() {
        assert!((castom_acos(0.0) - S21_M_PI / 2.0).abs() < EPS_10);
        assert!((castom_acos(1.0) - 0.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_asin() {
        assert!((castom_asin(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_asin(1.0) - S21_M_PI / 2.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_atan() {
        assert!((castom_atan(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_atan(1.0) - S21_M_PI / 4.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_ceil() {
        assert!((castom_ceil(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_ceil(0.5) - 1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_cos() {
        assert!((castom_cos(0.0) - 1.0).abs() < EPS_10);
        assert!((castom_cos(S21_M_PI) - -1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_exp() {
        assert!((castom_exp(0.0) - 1.0).abs() < EPS_10);
        assert!((castom_exp(1.0) - S21_M_E).abs() < EPS_10);
    }

    #[test]
    fn test_castom_fabs() {
        assert!((castom_fabs(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_fabs(-1.0) - 1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_floor() {
        assert!((castom_floor(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_floor(-0.5) - -1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_fmod() {
        assert!((castom_fmod(10.0, 3.0) - 1.0).abs() < EPS_10);
        assert!((castom_fmod(10.0, -3.0) - -2.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_log() {
        assert!((castom_log(1.0) - 0.0).abs() < EPS_10);
        assert!((castom_log(S21_M_E) - 1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_pow() {
        assert!((castom_pow(2.0, 0.0) - 1.0).abs() < EPS_10);
        assert!((castom_pow(2.0, 1.0) - 2.0).abs() < EPS_10);
        assert!((castom_pow(2.0, -1.0) - 0.5).abs() < EPS_10);
    }

    #[test]
    fn test_castom_sin() {
        assert!((castom_sin(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_sin(S21_M_PI / 2.0) - 1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_sqrt() {
        assert!((castom_sqrt(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_sqrt(4.0) - 2.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_tan() {
        assert!((castom_tan(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_tan(S21_M_PI / 4.0) - 1.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_trunc() {
        assert!((castom_trunc(0.0) - 0.0).abs() < EPS_10);
        assert!((castom_trunc(0.5) - 0.0).abs() < EPS_10);
    }

    #[test]
    fn test_castom_factorial() {
        assert_eq!(castom_factorial(0), 1);
        assert_eq!(castom_factorial(1), 1);
        assert_eq!(castom_factorial(5), 120);
    }
}
```