use std::{env, fs, path::PathBuf, thread, time::Duration};

use sysinfo::{Components, Networks, System};

const KHZ: f32 = 1_000.0;
const MHZ: f32 = 1_000_000.0;
const GHZ: f32 = 1_000_000_000.0;

const PATH_HWMON: &str = "/sys/class/hwmon";
const PATH_BLOCK: &str = "/sys/block";

fn main() {
    let disk = env::var("DISK");
    let interface = env::var("INTERFACE");

    let mut sys = System::new();
    let mut temp = Components::new_with_refreshed_list();
    let mut net = Networks::new_with_refreshed_list();

    temp.refresh(true);
    sys.refresh_all();
    thread::sleep(Duration::from_secs(1));
    net.refresh(true);
    sys.refresh_all();
    sys.refresh_cpu_all();
    sys.refresh_cpu_usage();
    sys.refresh_cpu_frequency();

    let cpu = CpuInfo::get_cpu(&sys, &temp);
    let ram = RamInfo::get_ram(&sys);
    let swap = SwapInfo::get_swap(&sys);

    println!("{cpu:?}\n");
    //println!("{ram:?}\n");
    //println!("{swap:?}\n");

    //println!("{net:?}\n");
    for t in temp.list() {
        //println!("{t:?}");
    }
}

fn conver_gib(num: u64) -> f32 {
    num as f32 / (1024.0 * 1024.0 * 1024.0)
}

struct Metrics {
    cpu: CpuInfo,
    ram: RamInfo,
    swap: SwapInfo,
}

#[derive(Debug)]
struct Frequency {
    frequency: f32,
    fre_type: String,
}

#[derive(Debug)]
struct CoreInfo {
    name: String,
    usage: f32,
    frequency: Frequency,
}

#[derive(Debug)]
struct CpuInfo {
    used: f32,
    nuclei: usize,
    fre_average: Frequency,
    temp: u8,
    cpu: Vec<CoreInfo>,
}

#[derive(Debug)]
struct RamInfo {
    used: f32,
    total: f32,
    available: f32,
    free: f32,
}

#[derive(Debug)]
struct SwapInfo {
    used: f32,
    total: f32,
    free: f32,
}

#[derive(Debug)]
struct Disk {
    name: String,
    temp: u8,
    read: f32,
    write: f32,
}

struct Amdgpu {
    used: u8,
    frequency: Frequency,
    temp: u8,
}

struct Vram {
    used: f32,
    total: f32,
    temp: u8,
    frequency: Frequency,
}

trait SearchFile {
    fn search_path(name: String) -> Option<PathBuf>;
}

impl Frequency {
    fn conver_hz(num: u64) -> Self {
        let hz = num as f32;
        let mut fre = Self {
            frequency: hz,
            fre_type: "Hz".to_string(),
        };
        if hz >= GHZ {
            fre.frequency = Self::op(hz, GHZ);
            fre.fre_type = "GHz".to_string();
        } else if hz >= MHZ {
            fre.frequency = Self::op(hz, MHZ);
            fre.fre_type = "MHz".to_string();
        } else if hz >= KHZ {
            fre.frequency = Self::op(hz, KHZ);
            fre.fre_type = "KHz".to_string();
        }

        fre
    }

    fn conver_mhz(num: u64) -> Self {
        let value = num as f32;

        if value >= KHZ {
            Self {
                frequency: Self::op(value, KHZ),
                fre_type: "GHz".to_string(),
            }
        } else {
            Self {
                frequency: value,
                fre_type: "MHz".to_string(),
            }
        }
    }

    fn op(val: f32, div: f32) -> f32 {
        val / div
    }
}

impl CpuInfo {
    fn get_cpu(sys: &System, temp: &Components) -> Self {
        let mut core_info = Vec::new();
        let mut average = 0;
        let cpu_temp = temp
            .iter()
            .find(|i| i.label().contains("coretemp Package id 0"))
            .and_then(|i| i.temperature())
            .unwrap_or(0.0);

        for cpu in sys.cpus() {
            average += cpu.frequency();

            core_info.push(CoreInfo {
                name: cpu.name().to_string(),
                usage: cpu.cpu_usage(),
                frequency: Frequency::conver_mhz(cpu.frequency()),
            });
        }

        average /= sys.cpus().len() as u64;

        CpuInfo {
            used: sys.global_cpu_usage(),
            nuclei: sys.cpus().len(),
            fre_average: Frequency::conver_mhz(average),
            temp: cpu_temp as u8,
            cpu: core_info,
        }
    }
}

impl RamInfo {
    fn get_ram(sys: &System) -> Self {
        RamInfo {
            used: conver_gib(sys.used_memory()),
            available: conver_gib(sys.available_memory()),
            total: conver_gib(sys.total_memory()),
            free: conver_gib(sys.free_memory()),
        }
    }
}

impl SwapInfo {
    fn get_swap(sys: &System) -> Self {
        SwapInfo {
            used: conver_gib(sys.used_swap()),
            free: conver_gib(sys.free_swap()),
            total: conver_gib(sys.total_swap()),
        }
    }
}

impl SearchFile for Amdgpu {
    fn search_path(name: String) -> Option<PathBuf> {
        let path_buf = PathBuf::from(PATH_HWMON);

        if let Ok(entrys) = fs::read_dir(&path_buf) {
            for entry in entrys.flatten() {
                let e = entry.path();
                let file_name = fs::read_to_string(e.join(&name));

                if let Ok(i) = file_name
                    && i.trim() == name
                {
                    return Some(e);
                }
            }
        }
        None
    }
}
