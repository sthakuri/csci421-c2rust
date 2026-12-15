### FILE: src/nand.rs
```rust
// Constants
pub const U4_MAX: u8 = 0b1111;
// Type alias
pub type U4 = u8;

// Function Declarations
pub fn nand(a: bool, b: bool) -> bool {
    !(a && b)
}

pub fn not(a: bool) -> bool {
    nand(a, true)
}

pub fn or(a: bool, b: bool) -> bool {
    nand(nand(a, true), nand(b, true))
}

pub fn and(a: bool, b: bool) -> bool {
    nand(nand(a, b), true)
}

pub fn xor(a: bool, b: bool) -> bool {
    or(and(a, not(b)), and(not(a), b))
}

pub fn add_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    *carry_result = or(or(and(a, b), carry), and(a, b));
    xor(xor(a, b), carry)
}

pub fn half_sub(a: bool, b: bool, carry_result: &mut bool) -> bool {
    *carry_result = and(not(a), b);
    xor(a, b)
}

pub fn sub_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    let mut b1 = false;
    let mut b2 = false;
    let result = half_sub(half_sub(a, b, &mut b1), carry, &mut b2);
    *carry_result = or(b1, b2);
    result
}

pub fn bll(x: bool) -> &'static str {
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
    result |= (add_bit((a >> 0) & 0b1 != 0, (b >> 0) & 0b1 != 0, carry, &mut carry) as U4) << 0;
    result |= (add_bit((a >> 1) & 0b1 != 0, (b >> 1) & 0b1 != 0, carry, &mut carry) as U4) << 1;
    result |= (add_bit((a >> 2) & 0b1 != 0, (b >> 2) & 0b1 != 0, carry, &mut carry) as U4) << 2;
    result |= (add_bit((a >> 3) & 0b1 != 0, (b >> 3) & 0b1 != 0, carry, &mut carry) as U4) << 3;
    result
}

pub fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    result |= (sub_bit((a >> 0) & 0b1 != 0, (b >> 0) & 0b1 != 0, carry, &mut carry) as U4) << 0;
    result |= (sub_bit((a >> 1) & 0b1 != 0, (b >> 1) & 0b1 != 0, carry, &mut carry) as U4) << 1;
    result |= (sub_bit((a >> 2) & 0b1 != 0, (b >> 2) & 0b1 != 0, carry, &mut carry) as U4) << 2;
    result |= (sub_bit((a >> 3) & 0b1 != 0, (b >> 3) & 0b1 != 0, carry, &mut carry) as U4) << 3;
    result
}

pub fn check_add() -> bool {
    // Example checks for addition
    add_u4(0b0010, 0b0010) == 0b0100 &&
    add_u4(0b0101, 0b1010) == 0b1111 &&
    add_u4(0b1111, 0b0001) == 0b0000 // This should overflow, but we are not handling it explicitly here
}

pub fn check_sub() -> bool {
    // Example checks for subtraction
    sub_u4(0b0100, 0b0010) == 0b0010 &&
    sub_u4(0b1111, 0b1010) == 0b0101 &&
    sub_u4(0b0000, 0b0001) == 0b1111 // This should underflow, but we are not handling it explicitly here
}
```