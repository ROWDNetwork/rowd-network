
use std::env;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!("ROWD Network Node v{VERSION}");
    println!();
    println!("Usage: rowd-node [OPTIONS]");
    println!();
    println!("Options:");
    println!("  -h, --help       Print help information");
    println!("  -V, --version    Print version information");
    println!("      --verbose    Enable verbose output");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return;
    }

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("rowd-node {VERSION}");
        return;
    }

    if args.iter().any(|arg| arg == "--verbose") {
        println!("ROWD Network Node v{VERSION}");
        println!("Verbose mode enabled.");
        println!("Node startup is not implemented yet.");
        return;
    }

    println!("ROWD Network Node v{VERSION}");
    println!("Early development build.");
    println!("Networking and consensus are not implemented yet.");
    println!("Use --help to see available options.");
}
