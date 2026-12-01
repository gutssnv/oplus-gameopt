// Reimplementation of the OPlus gameopt AIDL HAL service for MediaTek devices.
//
// Target interface: vendor.oplus.hardware.gameopt.IGameOptHalService (v1)
// Observed client domains (system_ext sepolicy): surfaceflinger, oiface,
// oplus_game_service. VINTF entry: IGameOptHalService/default (AIDL v1).
//
// Frequency nodes used by the shipped binary on this device:
//   /sys/devices/system/cpu/cpufreq/policy0/scaling_{max,min}_freq
//   /sys/devices/system/cpu/cpufreq/policy6/scaling_{max,min}_freq
//   /sys/class/devfreq/13000000.mali/{max,min}_freq
//
// Build as an aarch64-linux-android34 PIE and link against libbinder_ndk.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

#[repr(C)]
struct ABinderProcess {}
#[repr(C)]
struct AIBinder {}
#[repr(C)]
struct AParcel {}
#[repr(C)]
struct AStatus {}

#[link(name = "binder_ndk")]
extern "C" {
    fn ABinderProcess_setThreadPoolMaxThreadCount(num_threads: u32);
    fn ABinderProcess_startThreadPool();
    fn ABinderProcess_joinThreadPool();
    fn AIBinder_Class_define(
        interface_descriptor: *const c_char,
        on_create: Option<unsafe extern "C" fn(*const c_void) -> *mut AIBinder>,
        on_transact: Option<
            unsafe extern "C" fn(*const c_void, *const AIBinder, u32, *const AParcel, *mut AParcel) -> c_int,
        >,
    ) -> *const c_void;
    fn AIBinder_new(cls: *const c_void, user_data: *mut c_void) -> *mut AIBinder;
    fn AServiceManager_addService(binder: *const AIBinder, name: *const c_char) -> c_int;
    fn AParcel_readInt32(parcel: *const AParcel, value: *mut i32);
    fn AParcel_readInt64(parcel: *const AParcel, value: *mut i64);
    fn AParcel_readString(
        parcel: *const AParcel,
        out: *mut *const c_char,
        alloc: Option<unsafe extern "C" fn(*mut c_void, i32) -> *mut c_char>,
        context: *mut c_void,
    );
    fn AParcel_writeInt32(parcel: *mut AParcel, value: i32);
    fn AParcel_writeStatusHeader(parcel: *mut AParcel, status: *const AStatus);
    fn AStatus_newOk() -> *mut AStatus;
    fn AStatus_delete(status: *mut AStatus);
}

#[link(name = "log")]
extern "C" {
    fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...);
}

fn log_line(msg: &str) {
    let tag = CString::new("gameoptHal").unwrap();
    let line = CString::new(msg).unwrap();
    unsafe {
        __android_log_print(4, tag.as_ptr(), b"%s\0".as_ptr() as *const c_char, line.as_ptr());
    }
}

macro_rules! log_info {
    ($($arg:tt)*) => {{
        log_line(&format!($($arg)*));
    }};
}

const FIRST_CALL: u32 = 1;
const NOTIFY_GAME_INFO: u32 = FIRST_CALL;
const NOTIFY_SF_BUFFER_PRODUCED: u32 = FIRST_CALL + 1;
const NOTIFY_TGPA_FPS: u32 = FIRST_CALL + 2;
const SET_CALLBACK: u32 = FIRST_CALL + 3;
const SET_KEY_THREAD: u32 = FIRST_CALL + 4;
const UNSET_CALLBACK: u32 = FIRST_CALL + 5;

unsafe extern "C" fn on_create(_user: *const c_void) -> *mut AIBinder {
    ptr::null_mut()
}

unsafe extern "C" fn on_transact(
    _user: *const c_void,
    _binder: *const AIBinder,
    code: u32,
    data: *const AParcel,
    reply: *mut AParcel,
) -> c_int {
    let ok = AStatus_newOk();

    match code {
        NOTIFY_GAME_INFO => {
            let mut ty: i32 = 0;
            AParcel_readInt32(data, &mut ty);
            let mut raw: *const c_char = ptr::null();
            AParcel_readString(data, &mut raw, None, ptr::null_mut());
            let json = if raw.is_null() {
                String::new()
            } else {
                CStr::from_ptr(raw).to_string_lossy().into_owned()
            };

            // Recovered from the original HAL: type is a notification
            // discriminator and json is an opaque payload. Both are forwarded
            // into the internal message bus; the HAL does not parse a
            // frequency from them and does not write sysfs here.
            log_info!("notifyGameInfo type:{}, jsonData {}", ty, json);
        }
        NOTIFY_SF_BUFFER_PRODUCED => {
            let mut surface: i32 = 0;
            AParcel_readInt32(data, &mut surface);
            let mut time: i64 = 0;
            AParcel_readInt64(data, &mut time);
            let _ = (surface, time);
        }
        NOTIFY_TGPA_FPS => {
            let mut id: i32 = 0;
            AParcel_readInt32(data, &mut id);
            AParcel_writeInt32(reply, 0);
            let _ = id;
        }
        SET_CALLBACK => {
            let mut raw: *const c_char = ptr::null();
            AParcel_readString(data, &mut raw, None, ptr::null_mut());
            AParcel_writeInt32(reply, if raw.is_null() { -1 } else { 0 });
            log_info!("callback registered");
        }
        SET_KEY_THREAD => {
            let mut raw: *const c_char = ptr::null();
            AParcel_readString(data, &mut raw, None, ptr::null_mut());
            let _ = raw;
        }
        UNSET_CALLBACK => {
            let mut raw: *const c_char = ptr::null();
            AParcel_readString(data, &mut raw, None, ptr::null_mut());
            AParcel_writeInt32(reply, if raw.is_null() { -1 } else { 0 });
        }
        _ => {}
    }

    AParcel_writeStatusHeader(reply, ok);
    AStatus_delete(ok);
    0
}

fn main() {
    let descriptor = CString::new("vendor.oplus.hardware.gameopt.IGameOptHalService").unwrap();
    let name = CString::new("vendor.oplus.hardware.gameopt.IGameOptHalService/default").unwrap();

    unsafe {
        let cls = AIBinder_Class_define(
            descriptor.as_ptr(),
            Some(on_create),
            Some(on_transact),
        );
        let binder = AIBinder_new(cls, ptr::null_mut());
        if binder.is_null() {
            log_info!("AIBinder_Class_define failed");
            std::process::exit(1);
        }
        if AServiceManager_addService(binder, name.as_ptr()) != 0 {
            log_info!("addService failed");
            std::process::exit(1);
        }
        log_info!("GameOptHalservice ready");
        ABinderProcess_setThreadPoolMaxThreadCount(4);
        ABinderProcess_startThreadPool();
        ABinderProcess_joinThreadPool();
    }
}
