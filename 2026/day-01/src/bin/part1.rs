use day_01::part1::process;
use miette::Context;
use tracing_subscriber::{EnvFilter, fmt::format::FmtSpan};

#[tracing::instrument]
fn main() -> miette::Result<()> {
    tracing_subscriber::fmt()
    .with_env_filter(EnvFilter::from_default_env())
    .with_span_events(FmtSpan::CLOSE)
    //.without_time()
    //.with_target(false)
    .init();

    let file = include_str!("../../input1.txt");
    let result = process(file).context("process part 1")?;
    println!("{}", result);
    Ok(())
}
