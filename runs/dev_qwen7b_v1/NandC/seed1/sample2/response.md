### FILE: src/nand.rs
```rust
// Constants
pub const U4_MAX: u8 = 0b1111;
// Type alias
pub type U4 = u8;

// Function Definitions
fn nand_impl(a: bool, b: bool) -> bool {
    !(a && b)
}

fn not_impl(a: bool) -> bool {
    nand_impl(a, true)
}

fn or_impl(a: bool, b: bool) -> bool {
    !nand_impl(!a, !b)
}

fn and_impl(a: bool, b: bool) -> bool {
    !nand_impl(a, b)
}

fn xor_impl(a: bool, b: bool) -> bool {
    or_impl(and_impl(a, !b), and_impl(!a, b))
}

fn add_bit_impl(a: bool, b: bool, carry: bool) -> (bool, bool) {
    let mut carry_result = nand_impl(or_impl(a, b), or_impl(nand_impl(a, b), carry));
    let result = xor_impl(xor_impl(a, b), carry);
    (result, carry_result)
}

fn half_sub_impl(a: bool, b: bool) -> (bool, bool) {
    let mut carry_result = nand_impl(!a, b);
    let result = xor_impl(a, b);
    (result, carry_result)
}

fn sub_bit_impl(a: bool, b: bool, carry: bool) -> (bool, bool) {
    let (result1, carry1) = half_sub_impl(half_sub_impl(a, b).0, carry);
    let (result2, carry2) = half_sub_impl(result1, carry1);
    (result2, or_impl(carry1, carry2))
}

fn bll_impl(x: bool) -> &'static str {
    if x { "true" } else { "false" }
}

pub fn nand(a: bool, b: bool) -> bool {
    nand_impl(a, b)
}

pub fn not(a: bool) -> bool {
    not_impl(a)
}

pub fn or(a: bool, b: bool) -> bool {
    or_impl(a, b)
}

pub fn and(a: bool, b: bool) -> bool {
    and_impl(a, b)
}

pub fn xor(a: bool, b: bool) -> bool {
    xor_impl(a, b)
}

pub fn add_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    let (result, cr) = add_bit_impl(a, b, carry);
    *carry_result = cr;
    result
}

pub fn half_sub(a: bool, b: bool, carry_result: &mut bool) -> bool {
    let (result, cr) = half_sub_impl(a, b);
    *carry_result = cr;
    result
}

pub fn sub_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    let (result, cr) = sub_bit_impl(a, b, carry);
    *carry_result = cr;
    result
}

pub fn bll(x: bool) -> &'static str {
    bll_impl(x)
}

pub fn print_add_bit(a: bool, b: bool, carry: bool) {
    println!("a      : {}", bll(a));
    println!("b      : {}", bll(b));
    println!("carry  : {}", bll(carry));
    let (result, mut carry_result) = add_bit(a, b, carry, &mut carry_result);
    println!("result :");
    println!("  bit  : {}", bll(result));
    println!("  carry: {}", bll(carry_result));
}

pub fn add_u4(a: U4, b: U4) -> U4 {
    let mut result = 0;
    let mut carry = false;
    
    for i in 0..4 {
        let (bit, cr) = add_bit_impl((a >> i) & 1 == 1, (b >> i) & 1 == 1, carry);
        result |= (bit as u4) << i;
        carry = cr;
    }
    
    result | (carry as u4) << 4
}

pub fn sub_u4(a: U4, b: U4) -> U4 {
    let mut result = 0;
    let mut carry = false;
    
    for i in 0..4 {
        let (bit, cr) = sub_bit_impl((a >> i) & 1 == 1, (b >> i) & 1 == 1, carry);
        result |= (bit as u4) << i;
        carry = cr;
    }
    
    result
}

pub fn check_add() -> bool {
    // Simple addition test cases
    assert_eq!(add_u4(5, 7), 12);
    assert_eq!(add_u4(U4_MAX, 1), 0);
    true
}

pub fn check_sub() -> bool {
    // Simple subtraction test cases
    assert_eq!(sub_u4(12, 5), 7);
    assert_eq!(sub_u4(0, 1), U4_MAX);
    true
}
```