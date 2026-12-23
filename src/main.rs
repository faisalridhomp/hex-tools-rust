use std::io::{Read, Write};
use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!("usage:");
    eprintln!("  hex-tools-rust encode   [file|-]   bytes -> lowercase hex (default: stdin)");
    eprintln!("  hex-tools-rust decode   [file|-]   hex text -> raw bytes on stdout");
    eprintln!("  hex-tools-rust checksum [file|-]   print XOR checksum as 0xNN");
    ExitCode::from(2)
}

/// Read all bytes from a file, or from stdin when the path is `-` or absent.
fn read_input(path: Option<&str>) -> Result<Vec<u8>, String> {
    match path {
        None | Some("-") => {
            let mut buf = Vec::new();
            std::io::stdin()
                .read_to_end(&mut buf)
                .map_err(|e| format!("reading stdin: {e}"))?;
            Ok(buf)
        }
        Some(path) => std::fs::read(path).map_err(|e| format!("reading {path}: {e}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, path) = match args.as_slice() {
        [cmd] => (cmd.as_str(), None),
        [cmd, path] => (cmd.as_str(), Some(path.as_str())),
        _ => return usage(),
    };
    if !matches!(cmd, "encode" | "decode" | "checksum") {
        return usage();
    }

    let input = match read_input(path) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    match cmd {
        "encode" => println!("{}", hex_tools_rust::encode(&input)),
        "checksum" => println!("0x{:02x}", hex_tools_rust::xor_checksum(&input)),
        "decode" => {
            let text = match String::from_utf8(input) {
                Ok(text) => text,
                Err(_) => {
                    eprintln!("error: hex input is not valid UTF-8 text");
                    return ExitCode::from(1);
                }
            };
            match hex_tools_rust::decode(&text) {
                Ok(bytes) => {
                    if let Err(e) = std::io::stdout().write_all(&bytes) {
                        eprintln!("error: writing stdout: {e}");
                        return ExitCode::from(1);
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            }
        }
        _ => unreachable!(),
    }
    ExitCode::SUCCESS
}
