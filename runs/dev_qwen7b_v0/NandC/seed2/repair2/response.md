The error indicates that we need to pass a mutable reference to `carry_result` when calling `add_bit` and `sub_bit`. We should also ensure that `carry_result` is passed correctly to the inner calls. Here is the corrected Rust code:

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
    let mut c = carry;
    *carry_result = and(or(a, b), or(and(a, b), c));
    xor(xor(a, b), c)
}

fn half_sub(a: bool, b: bool, carry_result: &mut bool) -> bool {
    let mut c = false;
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

fn print_add_bit(a: bool, b: bool, carry: bool) {
    println!("a      : {}", bll(a));
    println!("b      : {}", bll(b));
    println!("carry  : {}", bll(carry));
    let mut res_carry = false;
    println!("result :");
    println!("  bit  : {}", bll(add_bit(a, b, carry, &mut res_carry)));
    println!("  carry: {}", bll(res_carry));
}

fn add_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    result |= ((add_bit((a >> 0) & 0b1, (b >> 0) & 0b1, carry, &mut carry)) as u8) << 0;
    result |= ((add_bit((a >> 1) & 0b1, (b >> 1) & 0b1, carry, &mut carry)) as u8) << 1;
    result |= ((add_bit((a >> 2) & 0b1, (b >> 2) & 0b1, carry, &mut carry)) as u8) << 2;
    result |= ((add_bit((a >> 3) & 0b1, (b >> 3) & 0b1, carry, &mut carry)) as u8) << 3;
    result
}

fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    result |= ((sub_bit((a >> 0) & 0b1, (b >> 0) & 0b1, carry, &mut carry)) as u8) << 0;
    result |= ((sub_bit((a >> 1) & 0b1, (b >> 1) & 0b1, carry, &mut carry)) as u8) << 1;
    result |= ((sub_bit((a >> 2) & 0b1, (b >> 2) & 0b1, carry, &mut carry)) as u8) << 2;
    result |= ((sub_bit((a >> 3) & 0b1, (b >> 3) & 0b1, carry, &mut carry)) as u8) << 3;
    result
}

fn check_add() -> bool {
    // Simple test cases for addition
    add_u4(0b1111, 0b1111) == 0b1110 &&
    add_u4(0b0000, 0b0000) == 0b0000 &&
    add_u4(0b1010, 0b0101) == 0b1111
}

fn check_sub() -> bool {
    // Simple test cases for subtraction
    sub_u4(0b1111, 0b1111) == 0b0000 &&
    sub_u4(0b0000, 0b0000) == 0b0000 &&
    sub_u4(0b1010, 0b0101) == 0b0101
}
```

This should resolve the errors you encountered and make the Rust code match the behavior of the original C code.