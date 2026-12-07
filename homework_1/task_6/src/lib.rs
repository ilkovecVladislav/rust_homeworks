pub fn add_u8_checked(a: u8, b: u8) -> Option<u8> {
    let a1 = u16::from(a);
    let b1 = u16::from(b);
    let result = a1 + b1;
    if result > u16::from(u8::MAX) {
        return None;
    }

    Some(result as u8)
}

pub fn add_u8_wrapping(a: u8, b: u8) -> u8 {
    let a1 = u16::from(a);
    let b1 = u16::from(b);
    let result = a1 + b1;

    (result % 256_u16) as u8
}

pub fn add_u8_saturating(a: u8, b: u8) -> u8 {
    let a1 = u16::from(a);
    let b1 = u16::from(b);
    let result = a1 + b1;
    if result > u16::from(u8::MAX) {
        return u8::MAX;
    }

    result as u8
}

#[test]
fn unsigned_overflow_modes() {
    assert_eq!(add_u8_checked(255, 1), None);
    assert_eq!(add_u8_wrapping(255, 1), 0);
    assert_eq!(add_u8_saturating(255, 1), 255);
    assert_eq!(add_u8_checked(10, 20), Some(30));
    assert_eq!(add_u8_wrapping(10, 20), 30);
    assert_eq!(add_u8_saturating(10, 20), 30);
}
