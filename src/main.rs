use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_xxd::{DumpOptions, hex_dump, hex_revert};

#[derive(Parser, Debug)]
#[command(
    name = "cli-xxd",
    version,
    about = "Create a hex dump or reverse a hex dump back into binary"
)]
struct Cli {
    /// Format COLS octets per line
    #[arg(short = 'c', long = "cols", default_value_t = 16)]
    cols: usize,

    /// Separate output by GROUP octets
    #[arg(short = 'g', long = "groupsize", default_value_t = 2)]
    group_size: usize,

    /// Stop after writing LEN octets
    #[arg(short = 'l', long = "len")]
    limit: Option<usize>,

    /// Start at SEEK bytes offset
    #[arg(short = 's', long = "seek", default_value_t = 0)]
    seek: u64,

    /// Output/parse plain continuous hexdump style
    #[arg(short = 'p', long = "plain")]
    plain: bool,

    /// Reverse operation: convert hexdump back into binary
    #[arg(short = 'r', long = "revert")]
    revert: bool,

    /// Input file (reads stdin when omitted)
    file: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let opts = DumpOptions {
        cols: cli.cols,
        group_size: cli.group_size,
        limit: cli.limit,
        seek: cli.seek,
        plain: cli.plain,
    };

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());

    let res = match &cli.file {
        Some(path) => File::open(path).and_then(|f| {
            let reader = BufReader::new(f);
            if cli.revert {
                hex_revert(reader, &mut writer, cli.plain)
            } else {
                hex_dump(reader, &mut writer, opts)
            }
        }),
        None => {
            let stdin = io::stdin();
            let reader = stdin.lock();
            if cli.revert {
                hex_revert(reader, &mut writer, cli.plain)
            } else {
                hex_dump(reader, &mut writer, opts)
            }
        }
    };

    let _ = writer.flush();
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cli-xxd: {err}");
            ExitCode::FAILURE
        }
    }
}
