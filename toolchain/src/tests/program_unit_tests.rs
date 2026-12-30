use basm::tokenize_instruction;
use test_case::test_case;

#[test_case("HALT" => true)]
#[test_case("LI R0 0:UMOD" => true)]
#[test_case("LI R0 -1:SMOD" => true)]
#[test_case("LI R0 8388608:UINT" => true)]
fn test_tokenize_is_ok(input: &str) -> bool
{
    let res = tokenize_instruction(input);
    match res
    {
        Ok(_) => true,
        Err(e) =>
        {
            println!("{:?}", e);
            false
        }
    }
}
