use cpu_info::CpuInfo;
use sysinfo::{System, RefreshKind, CpuRefreshKind, MemoryRefreshKind, Disks};
use std::{thread, time::Duration, io::{self, Write}};
use gfxinfo::active_gpu;

fn main() {
    let info = CpuInfo::new();
    println!("CPU Model: {} with architechture: {:?}", info.model, info.architecture);
    println!("There are {} logical processors.", info.total_logical_cores.unwrap_or(1));
    println!("There are {} cores, according to your operating system.\n", info.total_physical_cores.unwrap_or(1));

    match active_gpu() {
        Ok(gpu) => {
            println!("GPU vendor: {}", gpu.vendor());
            println!("GPU model: {}", gpu.model());
            println!("GPU family: {}", gpu.family());
            println!("GPU device ID: {}", gpu.device_id());

            // And with `gpu_info` feature enabled
            let gpuinfo = gpu.info();
            println!("Total VRAM: {} MB", gpuinfo.total_vram() / (1024 * 1024));
            println!("Used VRAM: {} MB", gpuinfo.used_vram() / (1024 * 1024));
            println!("Load: {}%", gpuinfo.load_pct());
            println!("Temperature: {} C", gpuinfo.temperature() / 1000);
        }
        Err(e) => {
            println!("GPU info unavailable: {}. This is most likely due to issues with the dependancy not liking your OS.", e);
        }
    }
    println!();

    // Print the 2 largest disks
    let disks = Disks::new_with_refreshed_list();
    let mut indices: Vec<usize> = (0..disks.list().len()).collect();
    indices.sort_by_key(|&i| std::cmp::Reverse(disks.list()[i].total_space()));

    for &i in indices.iter().take(2) {
        let disk = &disks.list()[i];
        println!(
            "Disk {:?} ({:?}): {} GB total, {} GB available",
            disk.name(),
            disk.mount_point(),
            disk.total_space() / 1_000_000_000,
            disk.available_space() / 1_000_000_000
        );
    }
    println!();

    let mut s = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything()),
    );
    s.refresh_cpu_all();
    s.refresh_memory();
    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);

    print!("\x1b[?25l");
    io::stdout().flush().unwrap();

    let mut first_iteration = true;

    loop {
        s.refresh_cpu_all();
        s.refresh_memory();
        let cpus = s.cpus();

        // line offset
        let line_count = cpus.len() + 1;

        if first_iteration {
            first_iteration = false;
        } else {
            print!("\x1b[{}A", line_count);
        }
        //the index color is ANSII, 9 is red, 10 is green, 11 is yellow
        for (count, cpu) in cpus.iter().enumerate() {
            let usage = cpu.cpu_usage();
            let mut index = 10;
            if usage > 80.0 {
                index = 9;
            } else if usage > 30.0 {
                index = 11;
            }
            println!("\x1b[38;5;{}mProcessor {} is at {:5.1}% usage.\x1b[0m\x1b[K", index, count, usage);
        }

        let used_gb = s.used_memory() as f64 / 1_073_741_824.0;
        let total_gb = s.total_memory() as f64 / 1_073_741_824.0;
        let ram_pct = (used_gb / total_gb) * 100.0;
        let ram_color = if ram_pct > 80.0 { 9 } else if ram_pct > 30.0 { 11 } else { 10 };
        println!(
            "\x1b[38;5;{}mRAM usage: {:.2} GB / {:.2} GB ({:.1}%)\x1b[0m\x1b[K",
            ram_color, used_gb, total_gb, ram_pct
        );

        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(2));
    }
}
