use basm::tokenize_instruction;
use test_case::test_case;

#[test_case("HALT" => true)]
fn test_tokenize_is_ok(input: &str) -> bool
{
    tokenize_instruction(input).is_ok()
}
