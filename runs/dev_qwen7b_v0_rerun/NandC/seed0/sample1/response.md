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
    let mut new_carry = false;
    let result = xor(xor(a, b), carry);
    new_carry = nand(nand(a, b), or(carry, and(a, b)));
    *carry_result = new_carry;
    result
}

fn half_sub(a: bool, b: bool, carry_result: &mut bool) -> bool {
    let mut new_carry = false;
    let result = xor(a, b);
    new_carry = nand(not(a), b);
    *carry_result = new_carry;
    result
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
    let mut carry_result = false;
    println!("result :");
    println!("  bit  : {}", bll(add_bit(a, b, carry, &mut carry_result)));
    println!("  carry: {}", bll(carry_result));
}

fn add_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1 != 0;
        let bit_b = (b >> i) & 0b1 != 0;
        let bit_result = add_bit(bit_a, bit_b, carry, &mut carry);
        result |= (bit_result as u8) << i;
    }
    result
}

fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1 != 0;
        let bit_b = (b >> i) & 0b1 != 0;
        let bit_result = sub_bit(bit_a, bit_b, carry, &mut carry);
        result |= (bit_result as u8) << i;
    }
    result
}

fn check_add() -> bool {
    // Simple addition test cases
    assert_eq!(add_u4(0b1010, 0b0101), 0b1111);
    assert_eq!(add_u4(0b0000, 0b0000), 0b0000);
    assert_eq!(add_u4(0b1111, 0b0001), 0b0000);
    true
}

fn check_sub() -> bool {
    // Simple subtraction test cases
    assert_eq!(sub_u4(0b1010, 0b0101), 0b0101);
    assert_eq!(sub_u4(0b0000, 0b0000), 0b0000);
    assert_eq!(sub_u4(0b1111, 0b0001), 0b1110);
    true
}
```

This Rust translation maintains the behavior of the original C code while adhering to the rules specified. Each function is implemented to replicate the logic of its C counterpart, ensuring that the interface remains consistent with the provided specifications.