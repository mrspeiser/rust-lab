#[derive(Debug, PartialEq)]
pub enum AmountError {
    Empty,
    Invalid,
}

pub fn parse_amount(input: &str) -> Result<i32, AmountError> {
    // this should be easy, but I have a headache and I'm missing something
    if input.is_empty() {
        Err(AmountError::Empty)
    } else {
        if input.parse::<i32>
    }
    
}

#[test]
fn test_parse_amount() {
    assert_eq!(parse_amount("100"), Ok(100));
    assert_eq!(parse_amount("  42  "), Ok(42));
    assert_eq!(parse_amount("-500"), Ok(-500));
    assert_eq!(parse_amount("0"), Ok(0));
    assert_eq!(parse_amount(""), Err(AmountError::Empty));
    assert_eq!(parse_amount("   "), Err(AmountError::Empty));
    assert_eq!(parse_amount("abc"), Err(AmountError::Invalid));
    assert_eq!(parse_amount("12.50"), Err(AmountError::Invalid));
    assert_eq!(parse_amount("2147483648"), Err(AmountError::Invalid));
}
