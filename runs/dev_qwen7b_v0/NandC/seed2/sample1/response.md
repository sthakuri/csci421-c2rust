### FILE: src/nand.rs
```rust
// Constants
pub const U4_MAX: u8 = 0b1111;
// Type alias
pub type U4 = u8;

// Function Definitions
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
    let (result, b1) = half_sub(half_sub(a, b, carry_result), carry, carry_result);
    *carry_result = or(b1, *carry_result);
    result
}

fn bll(x: bool) -> &'static str {
    if x { "true" } else { "false" }
}

fn print_add_bit(a: bool, b: bool, carry: bool) {
    println!("a      : {}", bll(a));
    println!("b      : {}", bll(b));
    println!("carry  : {}", bll(carry));
    let mut carry_result = false;
    let result = add_bit(a, b, carry, &mut carry_result);
    println!("result :");
    println!("  bit  : {}", bll(result));
    println!("  carry: {}", bll(carry_result));
}

fn add_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1 == 1;
        let bit_b = (b >> i) & 0b1 == 1;
        let bit_result = add_bit(bit_a, bit_b, carry, &mut carry);
        result |= (bit_result as u8) << i;
        carry = carry;
    }
    result
}

fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1 == 1;
        let bit_b = (b >> i) & 0b1 == 1;
        let bit_result = sub_bit(bit_a, bit_b, carry, &mut carry);
        result |= (bit_result as u8) << i;
        carry = carry;
    }
    result
}

fn check_add() -> bool {
    // Test cases for addition
    assert_eq!(add_u4(0b1010, 0b0101), 0b1111);
    assert_eq!(add_u4(0b1111, 0b0000), 0b1111);
    assert_eq!(add_u4(0b0000, 0b0000), 0b0000);
    // Add more test cases as needed
    true
}

fn check_sub() -> bool {
    // Test cases for subtraction
    assert_eq!(sub_u4(0b1010, 0b0101), 0b0101);
    assert_eq!(sub_u4(0b0000, 0b0000), 0b0000);
    // Add more test cases as needed
    true
}
```