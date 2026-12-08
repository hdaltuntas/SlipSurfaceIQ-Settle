//! Entry point for SlipSurfaceIQ Settle.

fn main() {
    if let Err(err) = slipsurface_settle::cli::run_cli() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
