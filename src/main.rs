#![forbid(unsafe_code)]

//! CLI for sigmaos-betteroffice.

use clap::{Parser, Subcommand};
use sigmaos_betteroffice::{default_docs_dir, export_pwa, serve_pwa, DocKind, Document};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "sigmaos-betteroffice",
    version,
    about = "SigmaOS offline-first office document suite (Docs, Sheets, Slides, Diagrams)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new document.
    New {
        name: String,
        /// text|sheet|slides
        #[arg(long, default_value = "text")]
        kind: String,
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Show document info / preview.
    Show {
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Validate a document file.
    Validate { file: PathBuf },
    /// List documents in a directory.
    List {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Export the zero-CDN offline-first BetterOffice PWA bundle.
    ExportPwa {
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Serve the BetterOffice PWA locally on 127.0.0.1.
    Serve {
        #[arg(long, default_value_t = 8421)]
        port: u16,
    },
}

fn parse_kind(s: &str) -> Result<DocKind, Box<dyn std::error::Error>> {
    Ok(match s {
        "text" => DocKind::Text,
        "sheet" => DocKind::Sheet,
        "slides" => DocKind::Slides,
        other => return Err(format!("unknown kind: {other}").into()),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    match Cli::parse().command {
        Commands::New { name, kind, dir } => {
            let dir = dir
                .or_else(default_docs_dir)
                .unwrap_or_else(|| PathBuf::from("."));
            std::fs::create_dir_all(&dir)?;
            let doc = Document::new(&name, parse_kind(&kind)?);
            let path = dir.join(format!("{}.sdoc", name.replace(' ', "-")));
            doc.save(&path)?;
            println!("created: {}", path.display());
        }
        Commands::Show { file, json } => {
            let doc = Document::load(&file)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&doc)?);
            } else {
                println!("# {} ({:?})", doc.name, doc.kind);
                println!("{}", doc.render_text());
            }
        }
        Commands::Validate { file } => {
            Document::load(&file)?;
            println!("valid: {}", file.display());
        }
        Commands::List { dir } => {
            let dir = dir
                .or_else(default_docs_dir)
                .unwrap_or_else(|| PathBuf::from("."));
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|x| x.to_str()) == Some("sdoc") {
                        println!("{}", p.display());
                    }
                }
            }
        }
        Commands::ExportPwa { out, json } => {
            let files = export_pwa(&out)?;
            if json {
                println!(
                    "{{\"exported\":{},\"out\":\"{}\"}}",
                    files.len(),
                    out.display()
                );
            } else {
                for f in files {
                    println!("exported: {}", f.display());
                }
            }
        }
        Commands::Serve { port } => {
            serve_pwa(port)?;
        }
    }
    Ok(())
}
