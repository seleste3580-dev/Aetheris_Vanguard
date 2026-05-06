use clap::{Parser, Subcommand};
use defensive::run_defensive_mode;
use offensive::run_offensive_mode;

/// Aetheris Vanguard - The Ultimate Unified Security Engine
/// Combines an ultra-fast Network Intelligence Scanner with an advanced Runtime EDR.
#[derive(Parser, Debug)]
#[command(name = "aetheris_vanguard")]
#[command(author = "Seleste Technologies")]
#[command(version = "1.0.0")]
#[command(about = "A highly powerful system-level security suite.", long_about = None)]
struct Cli {
    #[command(subcommand)]
    mode: Mode,
}

#[derive(Subcommand, Debug)]
enum Mode {
    /// Launches the Defensive EDR and Runtime Security Agent
    Defensive {
        /// Run as a daemon
        #[arg(short, long)]
        daemonize: bool,
    },
    /// Launches the Offensive Vulnerability and Network Scanner
    Offensive {
        /// Target IP or CIDR block
        #[arg(short, long)]
        target: String,
        /// Stealth mode (bypasses basic IDS)
        #[arg(short, long)]
        stealth: bool,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    println!("==================================================");
    println!("             AETHERIS VANGUARD v1.0.0             ");
    println!("==================================================");
    
    // Core crypto init (mock)
    core_crypto::init_secure_enclave();

    match &cli.mode {
        Mode::Defensive { daemonize } => {
            println!("[*] Initializing Defensive Subsystem (EDR)...");
            run_defensive_mode(*daemonize).await?;
        }
        Mode::Offensive { target, stealth } => {
            println!("[*] Initializing Offensive Subsystem (Scanner)...");
            run_offensive_mode(target, *stealth).await?;
        }
    }

    Ok(())
}
