// ============================================================================
//  BOILERPLATE : PerfReport (Rust)  |  IS2083 Lab 3
// ============================================================================
//  This boilerplate already compiles and runs. It prints the banner, computes
//  a score from stub numbers, and prints it. Your job is to replace each TODO
//  with a real reading from the sysinfo crate, following the handout, one at a
//  time. Run `cargo run` after each change to be sure it still builds.
//
//  The scoring logic and helpers are done for you. You mostly add println! and
//  set the mem_load and disk_used_pct variables from real data.
// ============================================================================

use sysinfo::{Disks, System};

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

// --- Given: findings + scoring (do not change) ------------------------------
struct Findings {
    mem_load: u64,
    disk_used_pct: f64,
}

fn compute_score(f: &Findings) -> i32 {
    let mut score: i32 = 100;
    if f.mem_load > 85 {
        score -= 25;
    } else if f.mem_load > 70 {
        score -= 10;
    }
    if f.disk_used_pct > 90.0 {
        score -= 25;
    } else if f.disk_used_pct > 75.0 {
        score -= 10;
    }
    if score < 0 {
        score = 0;
    }
    score
}

fn rating(score: i32) -> &'static str {
    if score >= 85 {
        "GOOD"
    } else if score >= 60 {
        "FAIR"
    } else {
        "POOR"
    }
}

fn main() {
    println!("==== PerfReport (Rust) ====");

    // This line makes the sysinfo tools available. You will read from `sys`.
    let mut sys = System::new_all();
    sys.refresh_all();

    println!("Logical processors : {}", sys.cpus().len());

    let total = sys.total_memory();
    let used = sys.used_memory();
    let free = total - used;
    let mem_load = if total > 0 { used * 100 / total } else { 0 };

    println!("Memory total (GB) : {:.2}", total as f64 / GB);
    println!("Memory free (GB)  : {:.2}", free as f64 / GB);
    println!("Memory in use (%) : {}", mem_load);

    println!("Uptime (minutes) : {}", System::uptime() / 60);

    let disks = Disks::new_with_refreshed_list();
    let mut disk_used_pct: f64 = 0.0;

    if let Some(disk) = disks.list().first() {
        let total = disk.total_space() as f64;
        let free = disk.available_space() as f64;

        if total > 0.0 {
            disk_used_pct = (total - free) / total * 100.0;
        }

        println!("Disk total (GB) : {:.2}", total / GB);
        println!("Disk free (GB)  : {:.2}", free / GB);
        println!("Disk used (%)   : {:.2}", disk_used_pct);
    }
    // Section 5: score (given, once the two variables above are real)
    let findings = Findings {
        mem_load,
        disk_used_pct,
    };
    let score = compute_score(&findings);
    println!("Efficiency score   : {} / 100 ({})", score, rating(score));
    println!("Done.");
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good_score() {
        let f = Findings {
            mem_load: 30,
            disk_used_pct: 50.0,
        };
        assert_eq!(compute_score(&f), 100);
    }

    #[test]
    fn test_fair_score() {
        let f = Findings {
            mem_load: 80,
            disk_used_pct: 80.0,
        };
        assert_eq!(compute_score(&f), 80);
    }

    #[test]
    fn test_poor_score() {
        let f = Findings {
            mem_load: 90,
            disk_used_pct: 95.0,
        };
        assert_eq!(compute_score(&f), 50);
    }
}
