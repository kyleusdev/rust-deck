use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{Networks, System};
use tracing::{debug, info};
use windows::core::{s, w, PCWSTR};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_FMT, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_MORE_DATA,
};

const PDH_FMT_NOCAP100: u32 = 0x00008000;

use crate::integrations::window::query_foreground_window;
use crate::protocol::{GameTelemetry, SystemTelemetry};
use crate::state::AppState;

const IGNORED_NON_GAME_PROCS: &[&str] = &[
    "explorer.exe",
    "dwm.exe",
    "searchhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "applicationframehost.exe",
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "discord.exe",
    "spotify.exe",
    "code.exe",
    "antigravity.exe",
    "cursor.exe",
    "windowsterminal.exe",
    "wt.exe",
    "powershell.exe",
    "cmd.exe",
    "obs64.exe",
    "deck-daemon.exe",
    "steamwebhelper.exe",
    "taskmgr.exe",
];

#[repr(C)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

type NvmlInitFn = unsafe extern "C" fn() -> c_int;
type NvmlShutdownFn = unsafe extern "C" fn() -> c_int;
type NvmlDeviceGetHandleByIndexFn = unsafe extern "C" fn(c_uint, *mut *mut c_void) -> c_int;
type NvmlDeviceGetNameFn = unsafe extern "C" fn(*mut c_void, *mut c_char, c_uint) -> c_int;
type NvmlDeviceGetUtilizationRatesFn =
    unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> c_int;
type NvmlDeviceGetTemperatureFn = unsafe extern "C" fn(*mut c_void, c_uint, *mut c_uint) -> c_int;
type NvmlDeviceGetMemoryInfoFn = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> c_int;

struct NvmlReader {
    module: HMODULE,
    device: *mut c_void,
    gpu_name: String,
    shutdown: NvmlShutdownFn,
    get_util: NvmlDeviceGetUtilizationRatesFn,
    get_temp: NvmlDeviceGetTemperatureFn,
    get_mem: NvmlDeviceGetMemoryInfoFn,
}

unsafe impl Send for NvmlReader {}

impl NvmlReader {
    fn try_load() -> Option<Self> {
        unsafe {
            let module = LoadLibraryW(w!("nvml.dll"))
                .or_else(|_| LoadLibraryW(w!("C:\\Windows\\System32\\nvml.dll")))
                .ok()?;

            let init: NvmlInitFn =
                std::mem::transmute(GetProcAddress(module, s!("nvmlInit_v2")).or_else(|| {
                    GetProcAddress(module, s!("nvmlInit"))
                })?);
            let shutdown: NvmlShutdownFn =
                std::mem::transmute(GetProcAddress(module, s!("nvmlShutdown"))?);
            let get_handle: NvmlDeviceGetHandleByIndexFn = std::mem::transmute(
                GetProcAddress(module, s!("nvmlDeviceGetHandleByIndex_v2"))
                    .or_else(|| GetProcAddress(module, s!("nvmlDeviceGetHandleByIndex")))?,
            );
            let get_name: NvmlDeviceGetNameFn =
                std::mem::transmute(GetProcAddress(module, s!("nvmlDeviceGetName"))?);
            let get_util: NvmlDeviceGetUtilizationRatesFn =
                std::mem::transmute(GetProcAddress(module, s!("nvmlDeviceGetUtilizationRates"))?);
            let get_temp: NvmlDeviceGetTemperatureFn =
                std::mem::transmute(GetProcAddress(module, s!("nvmlDeviceGetTemperature"))?);
            let get_mem: NvmlDeviceGetMemoryInfoFn =
                std::mem::transmute(GetProcAddress(module, s!("nvmlDeviceGetMemoryInfo"))?);

            if init() != 0 {
                let _ = FreeLibrary(module);
                return None;
            }

            let mut device: *mut c_void = std::ptr::null_mut();
            if get_handle(0, &mut device) != 0 || device.is_null() {
                shutdown();
                let _ = FreeLibrary(module);
                return None;
            }

            let mut name_buf = [0i8; 96];
            let gpu_name = if get_name(device, name_buf.as_mut_ptr(), name_buf.len() as u32) == 0 {
                CStr::from_ptr(name_buf.as_ptr())
                    .to_string_lossy()
                    .trim()
                    .to_string()
            } else {
                "NVIDIA GPU".to_string()
            };

            info!("NVML GPU telemetry initialized: {}", gpu_name);
            Some(Self {
                module,
                device,
                gpu_name,
                shutdown,
                get_util,
                get_temp,
                get_mem,
            })
        }
    }

    fn read(&self) -> (Option<f32>, Option<f32>, Option<u32>, Option<u32>) {
        unsafe {
            let mut util = NvmlUtilization { gpu: 0, memory: 0 };
            let gpu_pct = if (self.get_util)(self.device, &mut util) == 0 {
                Some(util.gpu.min(100) as f32)
            } else {
                None
            };

            let mut temp = 0u32;
            let temp_c = if (self.get_temp)(self.device, 0, &mut temp) == 0 {
                Some(temp as f32)
            } else {
                None
            };

            let mut mem = NvmlMemory {
                total: 0,
                free: 0,
                used: 0,
            };
            let (vram_used, vram_total) = if (self.get_mem)(self.device, &mut mem) == 0 {
                (
                    Some((mem.used / (1024 * 1024)) as u32),
                    Some((mem.total / (1024 * 1024)) as u32),
                )
            } else {
                (None, None)
            };

            (gpu_pct, temp_c, vram_used, vram_total)
        }
    }
}

impl Drop for NvmlReader {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown)();
            let _ = FreeLibrary(self.module);
        }
    }
}

struct PdhCounterArray {
    query: isize,
    counter: isize,
    primed: bool,
}

impl PdhCounterArray {
    fn open(counter_path: PCWSTR) -> Option<Self> {
        unsafe {
            let mut query: isize = 0;
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            let mut counter: isize = 0;
            if PdhAddEnglishCounterW(query, counter_path, 0, &mut counter) != 0 {
                let _ = PdhCloseQuery(query);
                return None;
            }
            Some(Self {
                query,
                counter,
                primed: false,
            })
        }
    }

    fn read(&mut self) -> Vec<(String, f64)> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return Vec::new();
            }
            if !self.primed {
                self.primed = true;
                return Vec::new();
            }

            let mut buf_size = 0u32;
            let mut item_count = 0u32;
            let fmt = PDH_FMT(PDH_FMT_DOUBLE.0 | PDH_FMT_NOCAP100);
            let status = PdhGetFormattedCounterArrayW(
                self.counter,
                fmt,
                &mut buf_size,
                &mut item_count,
                None,
            );
            if status != PDH_MORE_DATA || buf_size == 0 {
                return Vec::new();
            }

            let mut raw_buf = vec![0u8; buf_size as usize];
            let items_ptr = raw_buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(
                self.counter,
                fmt,
                &mut buf_size,
                &mut item_count,
                Some(items_ptr),
            ) != 0
            {
                return Vec::new();
            }

            let slice = std::slice::from_raw_parts(items_ptr, item_count as usize);
            let mut out = Vec::with_capacity(slice.len());
            for item in slice {
                if (item.FmtValue.CStatus == 0 || item.FmtValue.CStatus == 1)
                    && !item.szName.is_null()
                {
                    if let Ok(name) = item.szName.to_string() {
                        let val = item.FmtValue.Anonymous.doubleValue;
                        if val.is_finite() {
                            out.push((name, val));
                        }
                    }
                }
            }
            out
        }
    }
}

impl Drop for PdhCounterArray {
    fn drop(&mut self) {
        unsafe {
            if self.query != 0 {
                let _ = PdhCloseQuery(self.query);
            }
        }
    }
}

fn aggregate_total_gpu(samples: &[(String, f64)]) -> Option<f32> {
    if samples.is_empty() {
        return None;
    }
    let mut per_engine: HashMap<String, f64> = HashMap::new();
    for (name, val) in samples {
        let engine = name.rsplit("_engtype_").next().unwrap_or("3D").to_string();
        *per_engine.entry(engine).or_insert(0.0) += *val;
    }
    per_engine
        .values()
        .copied()
        .reduce(f64::max)
        .map(|v| v.clamp(0.0, 100.0) as f32)
}

fn aggregate_pid_gpu(samples: &[(String, f64)], pid: u32) -> Option<f32> {
    let prefix = format!("pid_{}_", pid);
    let mut per_engine: HashMap<&str, f64> = HashMap::new();
    for (name, val) in samples {
        if let Some(rest) = name.strip_prefix(&prefix) {
            *per_engine.entry(rest).or_insert(0.0) += *val;
        }
    }
    per_engine
        .values()
        .copied()
        .reduce(f64::max)
        .map(|v| v.clamp(0.0, 100.0) as f32)
}

fn aggregate_pid_vram_mb(samples: &[(String, f64)], pid: u32) -> Option<u32> {
    let prefix = format!("pid_{}_", pid);
    let mut total = 0.0;
    let mut found = false;
    for (name, val) in samples {
        if name.starts_with(&prefix) {
            total += *val;
            found = true;
        }
    }
    if found {
        Some((total / (1024.0 * 1024.0)).round() as u32)
    } else {
        None
    }
}

pub fn spawn_telemetry_worker(state: Arc<AppState>) {
    let rt = tokio::runtime::Handle::current();

    let _ = std::thread::Builder::new()
        .name("deck-telemetry".to_string())
        .spawn(move || {
            let mut sys = System::new();
            let mut networks = Networks::new_with_refreshed_list();
            let nvml = NvmlReader::try_load();
            let mut pdh_gpu_engine =
                PdhCounterArray::open(w!("\\GPU Engine(*)\\Utilization Percentage"));
            let mut pdh_gpu_mem =
                PdhCounterArray::open(w!("\\GPU Process Memory(*)\\Dedicated Usage"));

            if nvml.is_none() {
                debug!("NVML unavailable; using Windows PDH GPU counters");
            }

            let mut last_tick = Instant::now();
            let mut active_game: Option<(u32, String, String, Instant)> = None;

            loop {
                if state.client_count() == 0 {
                    rt.block_on(state.client_connected_notify.notified());
                    sys.refresh_cpu_usage();
                    networks.refresh(false);
                    if let Some(ref mut p) = pdh_gpu_engine {
                        let _ = p.read();
                    }
                    last_tick = Instant::now();
                    std::thread::sleep(Duration::from_millis(250));
                }

                let elapsed_secs = last_tick.elapsed().as_secs_f64().max(0.5);
                last_tick = Instant::now();

                sys.refresh_cpu_usage();
                sys.refresh_memory();
                networks.refresh(false);

                let cpu = (sys.global_cpu_usage() * 10.0).round() / 10.0;
                let bytes_per_gb = 1024.0_f64 * 1024.0 * 1024.0;
                let total_mem = sys.total_memory() as f64;
                let used_mem = sys.used_memory() as f64;
                let ram_used_gb = (((used_mem / bytes_per_gb) * 10.0).round() / 10.0) as f32;
                let ram_total_gb = (((total_mem / bytes_per_gb) * 10.0).round() / 10.0) as f32;
                let ram_percent = if total_mem > 0.0 {
                    (((used_mem / total_mem) * 1000.0).round() / 10.0) as f32
                } else {
                    0.0
                };

                let mut rx_bytes = 0u64;
                let mut tx_bytes = 0u64;
                for (_name, net) in &networks {
                    rx_bytes += net.received();
                    tx_bytes += net.transmitted();
                }
                let net_down_kbps = ((rx_bytes as f64 / 1024.0) / elapsed_secs) as f32;
                let net_up_kbps = ((tx_bytes as f64 / 1024.0) / elapsed_secs) as f32;

                let pdh_engine_samples = pdh_gpu_engine
                    .as_mut()
                    .map(|p| p.read())
                    .unwrap_or_default();
                let pdh_mem_samples = pdh_gpu_mem
                    .as_mut()
                    .map(|p| p.read())
                    .unwrap_or_default();

                let (gpu_percent, gpu_temp_c, vram_used_mb, vram_total_mb, gpu_name) =
                    if let Some(ref nv) = nvml {
                        let (pct, temp, used, total) = nv.read();
                        (
                            pct.or_else(|| aggregate_total_gpu(&pdh_engine_samples)),
                            temp,
                            used,
                            total,
                            Some(nv.gpu_name.clone()),
                        )
                    } else {
                        (
                            aggregate_total_gpu(&pdh_engine_samples),
                            None,
                            None,
                            None,
                            None,
                        )
                    };

                let fg = query_foreground_window();
                let fg_lower = fg.process_name.to_ascii_lowercase();
                let is_ignored = IGNORED_NON_GAME_PROCS.contains(&fg_lower.as_str());

                if fg.is_fullscreen && !fg.process_name.is_empty() && !is_ignored {
                    let needs_new = match &active_game {
                        Some((pid, _, _, _)) => *pid != fg.pid,
                        None => true,
                    };
                    if needs_new {
                        let nice_name = if !fg.title.trim().is_empty() {
                            fg.title.clone()
                        } else {
                            fg.process_name
                                .strip_suffix(".exe")
                                .unwrap_or(&fg.process_name)
                                .to_string()
                        };
                        active_game = Some((
                            fg.pid,
                            nice_name,
                            fg.process_name.clone(),
                            Instant::now(),
                        ));
                    }
                } else if let Some((gpid, _, _, _)) = &active_game {
                    if crate::integrations::window::process_name_from_pid(*gpid).is_none() {
                        active_game = None;
                    }
                }

                let game = if let Some((gpid, ref gname, ref gproc, started)) = active_game {
                    let g_gpu = aggregate_pid_gpu(&pdh_engine_samples, gpid);
                    let g_vram = aggregate_pid_vram_mb(&pdh_mem_samples, gpid);
                    GameTelemetry {
                        running: true,
                        name: gname.clone(),
                        process_name: gproc.clone(),
                        fps: None,
                        frame_time_ms: None,
                        gpu_percent: g_gpu.or(gpu_percent),
                        vram_mb: g_vram.or(vram_used_mb),
                        ram_mb: None,
                        session_seconds: started.elapsed().as_secs(),
                    }
                } else {
                    GameTelemetry::default()
                };

                let snapshot = SystemTelemetry {
                    cpu,
                    ram_used_gb,
                    ram_total_gb,
                    ram_percent,
                    gpu_percent,
                    gpu_temp_c,
                    vram_used_mb,
                    vram_total_mb,
                    gpu_name,
                    net_down_kbps: (net_down_kbps * 10.0).round() / 10.0,
                    net_up_kbps: (net_up_kbps * 10.0).round() / 10.0,
                    focused_process: fg.process_name,
                    game,
                };

                let st = state.clone();
                rt.spawn(async move {
                    st.update_system(snapshot).await;
                });

                std::thread::sleep(Duration::from_secs(2));
            }
        });
}
