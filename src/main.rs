use clap::Parser;
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Parser)]
#[command(name = "rust-process-watch")]
struct Args {
    #[arg(default_value = "10")]
    limit: usize,

    #[arg(short, long)]
    name: Option<String>,
}

fn main() {
    let args = Args::parse();
    let mut system = System::new_all();
    system.refresh_processes(ProcessesToUpdate::All, true);

    let mut processes: Vec<(Pid, String, f32, u64)> = system
        .processes()
        .iter()
        .filter_map(|(pid, process)| {
            let name = process.name().to_string_lossy().to_string();
            if args
                .name
                .as_ref()
                .is_some_and(|filter| !name.to_lowercase().contains(&filter.to_lowercase()))
            {
                return None;
            }
            Some((*pid, name, process.cpu_usage(), process.memory()))
        })
        .collect();

    processes.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    println!("PID\tCPU\tMEMORY\tNAME");
    for (pid, name, cpu, memory) in processes.into_iter().take(args.limit) {
        println!("{}\t{:.1}%\t{} KB\t{}", pid, cpu, memory / 1024, name);
    }
}
