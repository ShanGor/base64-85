use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

use anyhow::{Context, Result};
use base64::{engine::general_purpose, Engine as _};
use clap::{ArgGroup, Parser, ValueEnum};
use base85::{decode as base85_decode, encode as base85_encode};

#[derive(Copy, Clone, Debug, Eq, PartialEq, ValueEnum)]
enum Algorithm {
    Base64,
    Base85,
}

#[derive(Parser, Debug)]
#[command(name = "base64-85", about = "Base64/Base85 encoder and decoder")]
#[command(group = ArgGroup::new("mode").required(true).args(["encode", "decode"]))]
struct Cli {
    /// Encode the input
    #[arg(short = 'e', long)]
    encode: bool,

    /// Decode the input
    #[arg(short = 'd', long)]
    decode: bool,

    /// Algorithm to use (base64 or base85)
    #[arg(short = 'a', long, value_enum, default_value_t = Algorithm::Base64)]
    algorithm: Algorithm,

    /// Optional output file path (stdout if omitted)
    #[arg(short = 'o', long)]
    output: Option<PathBuf>,

    /// Input file to process
    input: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let input = fs::read(&cli.input)
        .with_context(|| format!("Failed to read input file {}", cli.input.display()))?;

    let output = if cli.encode {
        encode_bytes(&input, cli.algorithm).into_bytes()
    } else {
        let text = std::str::from_utf8(&input)
            .context("Decoding expects the input to be UTF-8 text")?;
        decode_text(text.trim(), cli.algorithm)?
    };

    write_output(cli.output.as_ref(), &output)
}

fn write_output(path: Option<&PathBuf>, data: &[u8]) -> Result<()> {
    match path {
        Some(path) => fs::write(path, data)
            .with_context(|| format!("Failed to write output to {}", path.display())),
        None => {
            let mut stdout = io::stdout();
            stdout
                .write_all(data)
                .context("Failed to write to stdout")?;
            stdout.flush().context("Failed to flush stdout")
        }
    }
}

fn encode_bytes(data: &[u8], algorithm: Algorithm) -> String {
    match algorithm {
        Algorithm::Base64 => general_purpose::STANDARD.encode(data),
        Algorithm::Base85 => base85_encode(data),
    }
}

fn decode_text(text: &str, algorithm: Algorithm) -> Result<Vec<u8>> {
    match algorithm {
        Algorithm::Base64 => general_purpose::STANDARD
            .decode(text)
            .context("Invalid base64 input"),
        Algorithm::Base85 => base85_decode(text).context("Invalid base85 input"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_base85_full_block() {
        let data = b"rust";
        let encoded = base85_encode(data);
        assert_eq!(encoded, "EclGF");
        let decoded = base85_decode(&encoded).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn round_trips_base85_partial_block() {
        let data = b"hi";
        let encoded = base85_encode(data);
        assert_eq!(encoded, "BP@");
        let decoded = base85_decode(&encoded).unwrap();
        assert_eq!(decoded, data);
    }
}
