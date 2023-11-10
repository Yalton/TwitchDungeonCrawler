use clap::Parser;

#[derive(Debug, Parser)]
struct Args {}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    Ok(())
}
