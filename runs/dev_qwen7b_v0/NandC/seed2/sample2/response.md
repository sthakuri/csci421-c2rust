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
    or(and(a, not(b)), and(not(a), b))
}

fn add_bit(a: bool, b: bool, carry: bool, carry_result: &mut bool) -> bool {
    let mut temp_carry = false;
    *carry_result = nand(or(a, b), or(and(a, b), carry));
    let result = xor(xor(a, b), carry);
    temp_carry = *carry_result;
    *carry_result = temp_carry;
    result
}

fn half_sub(a: bool, b: bool, carry_result: &mut bool) -> bool {
    let mut temp_carry = false;
    *carry_result = nand(not(a), b);
    let result = xor(a, b);
    temp_carry = *carry_result;
    *carry_result = temp_carry;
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

fn print_add_bit(a: bool, b: bool, carry: bool) {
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
        let bit_a = (a >> i) & 0b1;
        let bit_b = (b >> i) & 0b1;
        let bit_result = add_bit(bit_a != 0, bit_b != 0, carry, &mut carry);
        result |= (bit_result as u8) << i;
        carry = if carry { true } else { bit_a == 1 && bit_b == 1 };
    }
    result
}

fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let bit_a = (a >> i) & 0b1;
        let bit_b = (b >> i) & 0b1;
        let bit_result = sub_bit(bit_a != 0, bit_b != 0, carry, &mut carry);
        result |= (bit_result as u8) << i;
        carry = if carry { true } else { bit_a == 0 && bit_b == 1 };
    }
    result
}

fn check_add() -> bool {
    // Implement checks for addition functionality
    true
}

fn check_sub() -> bool {
    // Implement checks for subtraction functionality
    true
}
```