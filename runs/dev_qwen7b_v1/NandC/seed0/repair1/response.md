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
    let mut temp_carries = [false; 3];
    *carry_result = and(
        or(a, b),
        or(
            and(a, b),
            carry
        )
    );
    *carry_result = xor(*carry_result, or(a, b));
    temp_carries[0] = carry;
    temp_carries[1] = and(a, b);
    temp_carries[2] = or(a, b);

    xor(temp_carries[0], xor(temp_carries[1], temp_carries[2]))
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

fn print_add_bit(a: bool, b: bool, carry: bool) {
    println!("a      : {}", bll(a));
    println!("b      : {}", bll(b));
    println!("carry  : {}", bll(carry));
    let mut res_carry = false;
    let result = add_bit(a, b, carry, &mut res_carry);
    println!("result :");
    println!("  bit  : {}", bll(result));
    println!("  carry: {}", bll(res_carry));
}

fn add_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let a_bit = (a >> i) & 0b1 != 0;
        let b_bit = (b >> i) & 0b1 != 0;
        let bit_result = add_bit(a_bit, b_bit, carry, &mut carry);
        result |= (bit_result as u8) << i;
    }
    result
}

fn sub_u4(a: U4, b: U4) -> U4 {
    let mut carry = false;
    let mut result = 0;
    for i in 0..4 {
        let a_bit = (a >> i) & 0b1 != 0;
        let b_bit = (b >> i) & 0b1 != 0;
        let bit_result = sub_bit(a_bit, b_bit, carry, &mut carry);
        result |= (bit_result as u8) << i;
    }
    result
}

fn check_add() -> bool {
    assert_eq!(add_u4(0, 0), 0);
    assert_eq!(add_u4(0, 1), 1);
    assert_eq!(add_u4(1, 0), 1);
    assert_eq!(add_u4(1, 1), 0);
    // Add more checks as needed
    true
}

fn check_sub() -> bool {
    assert_eq!(sub_u4(0, 0), 0);
    assert_eq!(sub_u4(1, 0), 1);
    assert_eq!(sub_u4(1, 1), 0);
    // Add more checks as needed
    true
}
```

This should fix the compilation errors related to mutable references.