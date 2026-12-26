use std::collections::HashMap;
use std::sync::mpsc as std_mpsc;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};
use windows::core::{implement, Interface, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, AudioSessionStateActive, ERole,
    IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

use crate::integrations::window::process_name_from_pid;
use crate::protocol::{AudioDeviceInfo, AudioSessionInfo, AudioState};
use crate::state::AppState;

const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const IID_IPOLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

#[derive(Debug, Clone)]
pub enum AudioCommand {
    SetVolume(u8),
    ToggleMute,
    SetAppVolume { process_name: String, value: u8 },
    ToggleAppMute { process_name: String },
    SetFocusedVolume(u8),
    ToggleFocusedMute,
    SwitchDevice { device_id: Option<String>, cycle: bool },
    RefreshAll,
}

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback {
    rt: tokio::runtime::Handle,
    state: Arc<AppState>,
    device_name: String,
    device_id: String,
}

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(
        &self,
        pnotify: *mut AUDIO_VOLUME_NOTIFICATION_DATA,
    ) -> windows::core::Result<()> {
        if pnotify.is_null() {
            return Ok(());
        }
        unsafe {
            let data = &*pnotify;
            let volume = (data.fMasterVolume.clamp(0.0, 1.0) * 100.0).round() as u8;
            let muted = data.bMuted.as_bool();
            let st = self.state.clone();
            let device_name = self.device_name.clone();
            let device_id = self.device_id.clone();
            self.rt.spawn(async move {
                st.update_audio(AudioState {
                    volume,
                    muted,
                    device_name,
                    device_id,
                })
                .await;
            });
        }
        Ok(())
    }
}

pub fn spawn_audio_worker(
    state: Arc<AppState>,
    mut cmd_rx: mpsc::UnboundedReceiver<AudioCommand>,
) {
    let rt_handle = tokio::runtime::Handle::current();
    let (std_tx, std_rx) = std_mpsc::channel::<AudioCommand>();

    let std_tx_cmd = std_tx.clone();
    tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            if std_tx_cmd.send(cmd).is_err() {
                break;
            }
        }
    });

    let state_wake = state.clone();
    tokio::spawn(async move {
        loop {
            state_wake.client_connected_notify.notified().await;
            let _ = std_tx.send(AudioCommand::RefreshAll);
        }
    });

    let _ = std::thread::Builder::new()
        .name("wasapi-audio".to_string())
        .spawn(move || {
            run_wasapi_thread(state, rt_handle, std_rx);
        });
}

fn device_friendly_name(device: &IMMDevice) -> String {
    unsafe {
        if let Ok(store) = device.OpenPropertyStore(STGM_READ) {
            if let Ok(val) = store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME) {
                let s = val.to_string();
                if !s.trim().is_empty() {
                    return s;
                }
            }
        }
    }
    "Default Audio".to_string()
}

fn device_id_str(device: &IMMDevice) -> String {
    unsafe {
        device
            .GetId()
            .ok()
            .and_then(|p| p.to_string().ok())
            .unwrap_or_default()
    }
}

fn enumerate_render_devices(
    enumerator: &IMMDeviceEnumerator,
    default_id: &str,
) -> Vec<AudioDeviceInfo> {
    let mut devices = Vec::new();
    unsafe {
        let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return devices;
        };
        let count = collection.GetCount().unwrap_or(0);
        for i in 0..count {
            if let Ok(dev) = collection.Item(i) {
                let id = device_id_str(&dev);
                let name = device_friendly_name(&dev);
                if !id.is_empty() {
                    let is_default = id == default_id;
                    devices.push(AudioDeviceInfo {
                        id,
                        name,
                        is_default,
                    });
                }
            }
        }
    }
    devices
}

fn set_default_audio_endpoint(device_id: &str) -> Result<(), String> {
    unsafe {
        let unk: windows::core::IUnknown =
            CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
                .map_err(|e| format!("PolicyConfig unavailable: {}", e))?;

        let mut iface_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let qi_hr = (unk.vtable().QueryInterface)(
            unk.as_raw(),
            &IID_IPOLICY_CONFIG as *const GUID,
            &mut iface_ptr,
        );
        if qi_hr.is_err() || iface_ptr.is_null() {
            return Err("IPolicyConfig QueryInterface failed".to_string());
        }

        type SetDefaultEndpointFn =
            unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, ERole) -> HRESULT;
        type ReleaseFn = unsafe extern "system" fn(*mut std::ffi::c_void) -> u32;

        let vtable = *(iface_ptr as *const *const usize);
        let set_default: SetDefaultEndpointFn = std::mem::transmute(*vtable.add(13));
        let release: ReleaseFn = std::mem::transmute(*vtable.add(2));

        let wide = HSTRING::from(device_id);
        let mut last_hr = HRESULT(0);
        for role in [eConsole, eMultimedia, eCommunications] {
            let hr = set_default(iface_ptr, PCWSTR(wide.as_ptr()), role);
            if hr.is_err() {
                last_hr = hr;
            }
        }

        release(iface_ptr);

        if last_hr.is_err() {
            return Err(format!("SetDefaultEndpoint failed: {:?}", last_hr));
        }
    }
    Ok(())
}

fn enumerate_audio_sessions(device: &IMMDevice) -> Vec<AudioSessionInfo> {
    let mut by_proc: HashMap<String, AudioSessionInfo> = HashMap::new();
    unsafe {
        let Ok(mgr) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return Vec::new();
        };
        let Ok(enumerator) = mgr.GetSessionEnumerator() else {
            return Vec::new();
        };
        let count = enumerator.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = enumerator.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            if ctrl2.IsSystemSoundsSession() == S_OK {
                continue;
            }
            let pid = ctrl2.GetProcessId().unwrap_or(0);
            if pid == 0 {
                continue;
            }
            let Some(process_name) = process_name_from_pid(pid) else {
                continue;
            };
            let Ok(simple) = ctrl.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let volume = simple
                .GetMasterVolume()
                .map(|v| (v.clamp(0.0, 1.0) * 100.0).round() as u8)
                .unwrap_or(100);
            let muted = simple.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            let active = ctrl
                .GetState()
                .map(|s| s == AudioSessionStateActive)
                .unwrap_or(false);

            let raw_display = ctrl2
                .GetDisplayName()
                .ok()
                .and_then(|p| p.to_string().ok())
                .unwrap_or_default();
            let clean_display = if raw_display.trim().is_empty() || raw_display.starts_with('@') {
                process_name
                    .strip_suffix(".exe")
                    .or_else(|| process_name.strip_suffix(".EXE"))
                    .unwrap_or(&process_name)
                    .to_string()
            } else {
                raw_display
            };

            let key = process_name.to_ascii_lowercase();
            let replace = match by_proc.get(&key) {
                None => true,
                Some(existing) => !existing.active && active,
            };
            if replace {
                by_proc.insert(
                    key,
                    AudioSessionInfo {
                        pid,
                        process_name,
                        display_name: clean_display,
                        volume,
                        muted,
                        active,
                    },
                );
            }
        }
    }
    let mut list: Vec<AudioSessionInfo> = by_proc.into_values().collect();
    list.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
    });
    list
}

fn mutate_app_session(
    device: &IMMDevice,
    target_process: &str,
    set_volume: Option<u8>,
    toggle_mute: bool,
) -> bool {
    let target_lower = target_process.trim().to_ascii_lowercase();
    if target_lower.is_empty() {
        return false;
    }

    let mut matched_any = false;
    unsafe {
        let Ok(mgr) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return false;
        };
        let Ok(enumerator) = mgr.GetSessionEnumerator() else {
            return false;
        };
        let count = enumerator.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = enumerator.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let pid = ctrl2.GetProcessId().unwrap_or(0);
            let Some(proc_name) = process_name_from_pid(pid) else {
                continue;
            };
            if proc_name.to_ascii_lowercase() != target_lower {
                continue;
            }
            if let Ok(simple) = ctrl.cast::<ISimpleAudioVolume>() {
                if let Some(val) = set_volume {
                    let scalar = (val.min(100) as f32) / 100.0;
                    if simple.SetMasterVolume(scalar, std::ptr::null()).is_ok() {
                        matched_any = true;
                    }
                }
                if toggle_mute {
                    let cur = simple.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                    if simple.SetMute(!cur, std::ptr::null()).is_ok() {
                        matched_any = true;
                    }
                }
            }
        }
    }
    matched_any
}

fn run_wasapi_thread(
    state: Arc<AppState>,
    rt: tokio::runtime::Handle,
    rx: std_mpsc::Receiver<AudioCommand>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    let enumerator: Option<IMMDeviceEnumerator> =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok() };

    let mut current_device: Option<IMMDevice> = None;
    let mut current_device_id: Option<String> = None;
    let mut current_device_name = "Default Audio".to_string();
    let mut endpoint: Option<IAudioEndpointVolume> = None;
    let mut active_callback: Option<IAudioEndpointVolumeCallback> = None;

    let refresh_devices_and_sessions = |enumerator: &Option<IMMDeviceEnumerator>,
                                        current_device: &Option<IMMDevice>,
                                        current_device_id: &Option<String>| {
        if let Some(ref enum_ref) = enumerator {
            let devices = enumerate_render_devices(
                enum_ref,
                current_device_id.as_deref().unwrap_or(""),
            );
            let st = state.clone();
            rt.spawn(async move {
                st.update_audio_devices(devices).await;
            });
        }
        if let Some(ref dev) = current_device {
            let sessions = enumerate_audio_sessions(dev);
            let st = state.clone();
            rt.spawn(async move {
                st.update_audio_sessions(sessions).await;
            });
        }
    };

    let bind_default_endpoint = |enumerator: &Option<IMMDeviceEnumerator>,
                                 current_device: &mut Option<IMMDevice>,
                                 current_device_id: &mut Option<String>,
                                 current_device_name: &mut String,
                                 endpoint: &mut Option<IAudioEndpointVolume>,
                                 active_callback: &mut Option<IAudioEndpointVolumeCallback>| {
        let Some(ref enum_ref) = enumerator else {
            return;
        };
        unsafe {
            let Ok(device) = enum_ref.GetDefaultAudioEndpoint(eRender, eConsole) else {
                return;
            };
            let new_id = device_id_str(&device);
            if current_device_id.as_deref() == Some(new_id.as_str()) && endpoint.is_some() {
                return;
            }

            if let (Some(ref old_ep), Some(ref old_cb)) = (&endpoint, &active_callback) {
                let _ = old_ep.UnregisterControlChangeNotify(old_cb);
            }

            let new_name = device_friendly_name(&device);
            if let Ok(ep) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                let cb: IAudioEndpointVolumeCallback = VolumeCallback {
                    rt: rt.clone(),
                    state: state.clone(),
                    device_name: new_name.clone(),
                    device_id: new_id.clone(),
                }
                .into();
                let _ = ep.RegisterControlChangeNotify(&cb);

                let vol = ep
                    .GetMasterVolumeLevelScalar()
                    .map(|v| (v.clamp(0.0, 1.0) * 100.0).round() as u8)
                    .unwrap_or(50);
                let muted = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);

                let st = state.clone();
                let dn = new_name.clone();
                let did = new_id.clone();
                rt.spawn(async move {
                    st.update_audio(AudioState {
                        volume: vol,
                        muted,
                        device_name: dn,
                        device_id: did,
                    })
                    .await;
                });

                *current_device = Some(device);
                *current_device_id = Some(new_id);
                *current_device_name = new_name;
                *endpoint = Some(ep);
                *active_callback = Some(cb);
            }
        }
    };

    bind_default_endpoint(
        &enumerator,
        &mut current_device,
        &mut current_device_id,
        &mut current_device_name,
        &mut endpoint,
        &mut active_callback,
    );
    refresh_devices_and_sessions(&enumerator, &current_device, &current_device_id);
    info!("WASAPI master audio, per-app mixer, and device switcher started");

    loop {
        let poll_wait = if state.client_count() > 0 {
            Duration::from_millis(1200)
        } else {
            Duration::from_secs(4)
        };

        match rx.recv_timeout(poll_wait) {
            Ok(cmd) => {
                if endpoint.is_none() {
                    bind_default_endpoint(
                        &enumerator,
                        &mut current_device,
                        &mut current_device_id,
                        &mut current_device_name,
                        &mut endpoint,
                        &mut active_callback,
                    );
                }

                match cmd {
                    AudioCommand::SetVolume(v) => {
                        if let Some(ref ep) = endpoint {
                            unsafe {
                                let scalar = (v.min(100) as f32) / 100.0;
                                if let Err(e) = ep.SetMasterVolumeLevelScalar(scalar, std::ptr::null())
                                {
                                    debug!("SetMasterVolumeLevelScalar failed: {}", e);
                                    current_device_id = None;
                                    endpoint = None;
                                } else {
                                    let muted = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                                    let st = state.clone();
                                    let dn = current_device_name.clone();
                                    let did = current_device_id.clone().unwrap_or_default();
                                    rt.spawn(async move {
                                        st.update_audio(AudioState {
                                            volume: v.min(100),
                                            muted,
                                            device_name: dn,
                                            device_id: did,
                                        })
                                        .await;
                                    });
                                }
                            }
                        }
                    }
                    AudioCommand::ToggleMute => {
                        if let Some(ref ep) = endpoint {
                            unsafe {
                                let cur = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                                if ep.SetMute(!cur, std::ptr::null()).is_ok() {
                                    let vol = ep
                                        .GetMasterVolumeLevelScalar()
                                        .map(|v| (v.clamp(0.0, 1.0) * 100.0).round() as u8)
                                        .unwrap_or(50);
                                    let st = state.clone();
                                    let dn = current_device_name.clone();
                                    let did = current_device_id.clone().unwrap_or_default();
                                    rt.spawn(async move {
                                        st.update_audio(AudioState {
                                            volume: vol,
                                            muted: !cur,
                                            device_name: dn,
                                            device_id: did,
                                        })
                                        .await;
                                    });
                                }
                            }
                        }
                    }
                    AudioCommand::SetAppVolume {
                        process_name,
                        value,
                    } => {
                        if let Some(ref dev) = current_device {
                            if mutate_app_session(dev, &process_name, Some(value), false) {
                                let sessions = enumerate_audio_sessions(dev);
                                let st = state.clone();
                                rt.spawn(async move {
                                    st.update_audio_sessions(sessions).await;
                                });
                            }
                        }
                    }
                    AudioCommand::ToggleAppMute { process_name } => {
                        if let Some(ref dev) = current_device {
                            if mutate_app_session(dev, &process_name, None, true) {
                                let sessions = enumerate_audio_sessions(dev);
                                let st = state.clone();
                                rt.spawn(async move {
                                    st.update_audio_sessions(sessions).await;
                                });
                            }
                        }
                    }
                    AudioCommand::SetFocusedVolume(value) => {
                        let focused =
                            rt.block_on(async { state.focused_process.read().await.clone() });
                        if let Some(ref dev) = current_device {
                            if mutate_app_session(dev, &focused, Some(value), false) {
                                let sessions = enumerate_audio_sessions(dev);
                                let st = state.clone();
                                rt.spawn(async move {
                                    st.update_audio_sessions(sessions).await;
                                });
                            }
                        }
                    }
                    AudioCommand::ToggleFocusedMute => {
                        let focused =
                            rt.block_on(async { state.focused_process.read().await.clone() });
                        if let Some(ref dev) = current_device {
                            if mutate_app_session(dev, &focused, None, true) {
                                let sessions = enumerate_audio_sessions(dev);
                                let st = state.clone();
                                rt.spawn(async move {
                                    st.update_audio_sessions(sessions).await;
                                });
                            }
                        }
                    }
                    AudioCommand::SwitchDevice { device_id, cycle } => {
                        if let Some(ref enum_ref) = enumerator {
                            let all_devices = enumerate_render_devices(
                                enum_ref,
                                current_device_id.as_deref().unwrap_or(""),
                            );
                            let favorites = rt.block_on(async {
                                state.config.read().await.favorite_audio_devices.clone()
                            });

                            let target = if let Some(ref id) = device_id {
                                all_devices.iter().find(|d| d.id == *id || d.name == *id).cloned()
                            } else if cycle && !all_devices.is_empty() {
                                let pool: Vec<&AudioDeviceInfo> = if !favorites.is_empty() {
                                    let filtered: Vec<&AudioDeviceInfo> = all_devices
                                        .iter()
                                        .filter(|d| favorites.contains(&d.id))
                                        .collect();
                                    if filtered.len() >= 2 {
                                        filtered
                                    } else {
                                        all_devices.iter().collect()
                                    }
                                } else {
                                    all_devices.iter().collect()
                                };

                                let cur_idx = pool
                                    .iter()
                                    .position(|d| Some(d.id.as_str()) == current_device_id.as_deref())
                                    .unwrap_or(0);
                                Some((*pool[(cur_idx + 1) % pool.len()]).clone())
                            } else {
                                None
                            };

                            if let Some(dev_info) = target {
                                match set_default_audio_endpoint(&dev_info.id) {
                                    Ok(()) => {
                                        current_device_id = None;
                                        bind_default_endpoint(
                                            &enumerator,
                                            &mut current_device,
                                            &mut current_device_id,
                                            &mut current_device_name,
                                            &mut endpoint,
                                            &mut active_callback,
                                        );
                                        refresh_devices_and_sessions(
                                            &enumerator,
                                            &current_device,
                                            &current_device_id,
                                        );
                                        state.toast(
                                            "success",
                                            format!("Output: {}", dev_info.name),
                                            None,
                                        );
                                    }
                                    Err(e) => {
                                        warn!("Failed to switch audio output device: {}", e);
                                        state.toast("error", "Audio switch failed", Some(e));
                                    }
                                }
                            }
                        }
                    }
                    AudioCommand::RefreshAll => {
                        bind_default_endpoint(
                            &enumerator,
                            &mut current_device,
                            &mut current_device_id,
                            &mut current_device_name,
                            &mut endpoint,
                            &mut active_callback,
                        );
                        refresh_devices_and_sessions(
                            &enumerator,
                            &current_device,
                            &current_device_id,
                        );
                    }
                }
            }
            Err(std_mpsc::RecvTimeoutError::Timeout) => {
                bind_default_endpoint(
                    &enumerator,
                    &mut current_device,
                    &mut current_device_id,
                    &mut current_device_name,
                    &mut endpoint,
                    &mut active_callback,
                );
                if state.client_count() > 0 {
                    refresh_devices_and_sessions(&enumerator, &current_device, &current_device_id);
                }
            }
            Err(std_mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    if let (Some(ref ep), Some(ref cb)) = (&endpoint, &active_callback) {
        unsafe {
            let _ = ep.UnregisterControlChangeNotify(cb);
        }
    }

    unsafe {
        CoUninitialize();
    }
}
