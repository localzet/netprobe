use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "netprobe")]
#[command(about = "Глубокая диагностика сети: трассировка, сравнение, анализ блокировок")]
struct Args {
    #[arg(short, long, default_value = "8.8.8.8")]
    target: String,

    #[arg(short, long, default_value = "icmp")]
    method: ProbeMethod,

    #[arg(short, long, default_value = "30")]
    max_ttl: u8,

    #[arg(short, long, default_value = "3")]
    count: u8,

    #[arg(short, long)]
    compare: bool,

    #[arg(short, long)]
    mtr: bool,

    #[arg(long)]
    log_dir: Option<PathBuf>,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum ProbeMethod {
    Icmp,
    Udp,
    Tcp,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let args = Args::parse();

    if args.mtr {
        ui::mtr::run_mtr(&args).await?;
    } else {
        let result = probe::run_trace(&args).await?;
        report::print_report(&result);
        logging::save_report(&result, &args.log_dir)?;

        if args.compare {
            if let Some(diff) = logging::compare_last_two()? {
                report::print_diff(&diff);
            }
        }
    }

    Ok(())
}