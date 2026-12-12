use crate::common::*;
use miette::miette;
use nom::{Parser, combinator::all_consuming};

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let barcode = parse_input(input)?;
    let result = least_instructions(&barcode);
    Ok(result.to_string())
}

#[tracing::instrument(skip_all)]
fn parse_input(input: &str) -> miette::Result<BarCode> {
    let joined = input.lines().map(str::trim).collect::<String>();

    let (_, barcode) = all_consuming(parse_barcode)
        .parse(joined.as_str())
        .map_err(|e| miette!("failed to parse input: {}", e))?;

    Ok(barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}
