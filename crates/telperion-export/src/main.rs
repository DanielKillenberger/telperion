//! `telperion-export <preset-id> <out.glb>`: a shipped preset's tree at its
//! own age and seed, with its skin and collision capsules, as GLB.
use std::process::ExitCode;
use telperion_core::presets::by_identity;
use telperion_export::{export, Options};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, out] = args.as_slice() else {
        eprintln!("usage: telperion-export <preset-id> <out.glb>");
        return ExitCode::from(2);
    };
    let written = by_identity(id)
        .and_then(|family| export(&family, Options::default()))
        .map_err(|e| e.to_string())
        .and_then(|glb| {
            std::fs::write(out, &glb)
                .map(|()| glb.len())
                .map_err(|e| format!("{out}: {e}"))
        });
    match written {
        Ok(bytes) => {
            println!("{out}: {bytes} bytes");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("telperion-export: {reason}");
            ExitCode::FAILURE
        }
    }
}
