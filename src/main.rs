use std::fs;
use std::io::Write;
use fs_extra::dir::{copy, CopyOptions};
use clap::Parser;
use clap_derive::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    cmd: Commands
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    Build{instance: String},
    Run{instance: String},
}
fn main() {
    let args = Args::parse();
    match args.cmd {
        Commands::Build{instance} => {
            println!("Starting Build...");
            std::process::Command::new("helix").arg("build").arg(instance.clone()).status().unwrap();
            println!("Finished Build!");
            fs::create_dir_all(format!(".nanohelix/{}", instance)).unwrap();
            let opt = CopyOptions::new().overwrite(true).copy_inside(true);
            copy(format!(".helix/{}/helix-repo-copy/", instance), format!(".nanohelix/{}", instance), &opt).unwrap();
            copy(format!(".helix/{}/helix-container/", instance), format!(".nanohelix/{}/helix-repo-copy", instance), &opt).unwrap();
            println!("Building Binary...");
            std::process::Command::new("cargo").arg("build").arg("--release").current_dir(format!(".nanohelix/{}/helix-repo-copy/helix-container", instance)).status().unwrap();
            fs::create_dir_all(format!(".nanohelix/{}/build", instance)).expect("failed to create build directory");
            fs::create_dir_all(format!(".nanohelix/{}/fs", instance)).expect("failed to create fs directory");
            fs::copy(format!(".nanohelix/{}/helix-repo-copy/target/release/helix-container", instance), format!(".nanohelix/{}/fs/helixdb", instance)).expect("failed to copy build file");
            println!("Done!");
            let mut ops = fs::File::create(format!(".nanohelix/{}/fs/ops.json", instance)).expect("failed to create config file");
            ops.write("{
  \"Mounts\": { \"helixdb-data\": \"/root\"},
  \"RunConfig\": { \"Memory\": \"2g\", \"Ports\": [\"6969\"] }
}".as_bytes()).expect("failed to write to config file");
            ops.flush().expect("failed to flush config file");
            std::process::Command::new("ops").arg("build").arg("-c").arg("ops.json").arg("helixdb").current_dir(format!(".nanohelix/{}/fs", instance)).status().unwrap();
        }
        Commands::Run{instance} => {
            println!("Starting Build...");
            std::process::Command::new("helix").arg("build").arg(instance.clone()).status().unwrap();
            println!("Finished Build!");
            fs::create_dir_all(format!(".nanohelix/{}", instance)).unwrap();
            let opt = CopyOptions::new().overwrite(true).copy_inside(true);
            copy(format!(".helix/{}/helix-repo-copy/", instance), format!(".nanohelix/{}", instance), &opt).unwrap();
            copy(format!(".helix/{}/helix-container/", instance), format!(".nanohelix/{}/helix-repo-copy", instance), &opt).unwrap();
            println!("Building Binary...");
            std::process::Command::new("cargo").arg("build").arg("--release").current_dir(format!(".nanohelix/{}/helix-repo-copy/helix-container", instance)).status().unwrap();
            fs::create_dir_all(format!(".nanohelix/{}/build", instance)).expect("failed to create build directory");
            fs::create_dir_all(format!(".nanohelix/{}/fs", instance)).expect("failed to create fs directory");
            fs::copy(format!(".nanohelix/{}/helix-repo-copy/target/release/helix-container", instance), format!(".nanohelix/{}/fs/helixdb", instance)).expect("failed to copy build file");
            println!("Done!");
            let mut ops = fs::File::create(format!(".nanohelix/{}/fs/ops.json", instance)).expect("failed to create config file");
            ops.write("{
  \"Mounts\": { \"helixdb-data\": \"/root\"},
  \"RunConfig\": { \"Memory\": \"2g\", \"Ports\": [\"6969\"] }
}".as_bytes()).expect("failed to write to config file");
            ops.flush().expect("failed to flush config file");
            std::process::Command::new("ops").arg("run").arg("-c").arg("ops.json").arg("helixdb").current_dir(format!(".nanohelix/{}/fs", instance)).status().unwrap();
        }
    }
}
