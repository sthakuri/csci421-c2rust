### FILE: src/nand.rs
```rust
// Constants
pub const U4_MAX: u8 = 0b1111;
// Type alias
pub type U4 = u8;

// Function Implementations
fn nand(a: bool, b: bool) -> bool {
    !(a && b)
}

fn not(a: bool) -> bool {
    nand(a, true)
}

fn or(a: bool, b: bool) -> bool {
    !nand(!a, !b)
}

fn and(a: bool, b: bool) -> bool {
    !nand(a, b)
}

fn xor(a: bool, b: bool) -> bool {
    or(and(a, !b), and(!a, b))
}

fn add_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    *carry_result = and(or(a, b), or(and(a, b), carry));
    xor(xor(a, b), carry)
}

fn half_sub(a: bool, b: bool, carry_result: &mut bool) -> bool {
    *carry_result = and(!a, b);
    xor(a, b)
}

fn sub_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    let mut b1 = false;
    let mut b2 = false;
    let result = half_sub(half_sub(a, b, &mut b1), carry, &mut b2);
    *carry_result = or(b1, b2);
    result
}

fn bll(x: bool) -> &'static str {
    if x { "true" } else { "false" }
}

pub fn print_add_bit(a: bool, b: bool, carry: bool) {
    println!("a      : {}", bll(a));
    println!("b      : {}", bll(b));
    println!("carry  : {}", bll(carry));
    let mut res_carry = false;
    println!("result :");
    println!("  bit  : {}", bll(add_bit(a, b, carry, &mut res_carry)));
    println!("  carry: {}", bll(res_carry));
}

pub fn add_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1;
        let bit_b = (b >> i) & 0b1;
        result |= (add_bit(bit_a != 0, bit_b != 0, carry, &mut carry) as U4) << i;
    }
    result
}

pub fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1;
        let bit_b = (b >> i) & 0b1;
        result |= (sub_bit(bit_a != 0, bit_b != 0, carry, &mut carry) as U4) << i;
    }
    result
}

pub fn check_add() -> bool {
    // Test cases for addition
    assert_eq!(add_u4(0, 0), 0);
    assert_eq!(add_u4(0, 1), 1);
    assert_eq!(add_u4(1, 0), 1);
    assert_eq!(add_u4(1, 1), 0);
    assert_eq!(add_u4(U4_MAX, 0), U4_MAX);
    assert_eq!(add_u4(U4_MAX, 1), 0);
    true
}

pub fn check_sub() -> bool {
    // Test cases for subtraction
    assert_eq!(sub_u4(0, 0), 0);
    assert_eq!(sub_u4(1, 0), 1);
    assert_eq!(sub_u4(1, 1), 0);
    assert_eq!(sub_u4(U4_MAX, 0), U4_MAX);
    assert_eq!(sub_u4(U4_MAX, 1), U4_MAX - 1);
    true
}
```

This translation maintains the behavior of the original C code in Rust, adhering to the specified rules. Each function is implemented according to its C counterpart, ensuring that the logic and functionality remain consistent. Additionally, test functions (`check_add` and `check_sub`) are provided to verify the correctness of the implementations.