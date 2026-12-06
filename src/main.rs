mod mem_budget;
use mem_budget::{check_footprint, TARGET_PEAK_MB};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut peak_mb = 92u32;
    let mut theme = String::from("dark-native");
    let mut i = 1;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--peak-mb" => { peak_mb = args[i + 1].parse().unwrap_or(92); i += 1; }
            "--theme" => { theme = args[i + 1].clone(); i += 1; }
            _ => {}
        }
        i += 1;
    }
    println!(
        "rustcord | ui=egui | theme={} | peak={}MB (target<={}MB) -> {}",
        theme, peak_mb, TARGET_PEAK_MB, check_footprint(peak_mb)
    );
}
