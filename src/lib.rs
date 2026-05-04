use crate::helper::{get_hachimi_and_interceptor, rehook};
use crate::il2cpp::helper::log;
use crate::plugin_api::{InitResult, Vtable};
use std::cell::LazyCell;
use std::ffi::c_void;
use std::ptr::null_mut;

mod helper;
mod il2cpp;
mod plugin_api;

pub static mut VTABLE: Option<&'static Vtable> = None;
static mut ENABLE: bool = false;

// type ResizeBuffersFn = extern "C" fn(f32, f32);
//
// static mut RESIZE_BUFFERS_OLD_HOOK: *mut c_void = null_mut();
// static mut RESIZE_BUFFERS_ORIG: *mut c_void = null_mut();

static mut GET_HEIGHT_ORIG: *mut c_void = null_mut();
static mut GET_WIDTH_ORIG: *mut c_void = null_mut();
static mut GET_HEIGHT_OLD_HOOK: *mut c_void = null_mut();
static mut GET_WIDTH_OLD_HOOK: *mut c_void = null_mut();

// unsafe extern "C" fn ResizeBuffers(widthScale: f32, heightScale: f32) {
//     let orig_fn: ResizeBuffersFn = std::mem::transmute(RESIZE_BUFFERS_ORIG);
//     if ENABLE {
//         log(3, "执行0.01倍原函数");
//         orig_fn(0.01, 0.01);
//     } else {
//         let old_hook_fn: ResizeBuffersFn = std::mem::transmute(RESIZE_BUFFERS_OLD_HOOK);
//         log(3, "执行1倍原函数");
//         orig_fn(widthScale, heightScale);
//     }
// }
type GetWidthFn = extern "C" fn() -> i32;
type GetHeightFn = extern "C" fn() -> i32;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hachimi_init(vtable: *mut Vtable, version: i32) -> InitResult {
    if vtable.is_null() {
        return InitResult::Ok;
    }
    VTABLE = Some(&*vtable);
    il2cpp::helper::init(VTABLE.unwrap());
    gui(&*vtable);
    hook(&*vtable);
    InitResult::Ok
}
extern "C" fn get_Height() -> i32 {
    unsafe {
        match ENABLE {
            true => 96,
            false => {
                let orig_fn: GetHeightFn = std::mem::transmute(GET_HEIGHT_OLD_HOOK);
                orig_fn()
            }
        }
    }
}
extern "C" fn get_Width() -> i32 {
    unsafe {
        match ENABLE {
            true => 54,
            false => {
                let orig_fn: GetWidthFn = std::mem::transmute(GET_WIDTH_OLD_HOOK);
                orig_fn()
            }
        }
    }
}
unsafe fn hook(vtable: &Vtable) {
    // let mut resize_buffers_start: *mut c_void = (vtable.il2cpp_resolve_icall)(
    //     c"UnityEngine.ScalableBufferManager::ResizeBuffers(System.Single,System.Single)".as_ptr(),
    // ) as _;
    // let (_, interceptor) = get_hachimi_and_interceptor();
    // RESIZE_BUFFERS_ORIG =
    //     (vtable.interceptor_hook)(interceptor, resize_buffers_start, ResizeBuffers as _);

    if let Ok((orig, old)) = rehook(
        vtable,
        "umamusume.dll",
        "Gallop",
        "Screen",
        "get_Height",
        0,
        get_Height as _,
    ) {
        GET_HEIGHT_ORIG = orig;
        GET_HEIGHT_OLD_HOOK = old;
    }
    if let Ok((orig, old)) = rehook(
        vtable,
        "umamusume.dll",
        "Gallop",
        "Screen",
        "get_Width",
        0,
        get_Width as _,
    ) {
        GET_WIDTH_ORIG = orig;
        GET_WIDTH_OLD_HOOK = old;
    }
    // log(3,format!("重新hook，height{{orig:{}, old:{}}}, width{{orig:{}, old:{}}}",
    //               GET_HEIGHT_ORIG as usize,GET_HEIGHT_OLD_HOOK as usize,GET_WIDTH_ORIG as usize,GET_WIDTH_OLD_HOOK as usize).as_str());
}

extern "C" fn gui_callback(ui: *mut c_void, userdata: *mut c_void) {
    unsafe {
        let vtable = VTABLE.unwrap();
        let msg = match ENABLE {
            true => c"关闭挂机",
            false => c"启用挂机",
        };
        if (vtable.gui_ui_button)(ui, msg.as_ptr()) {
            ENABLE = !ENABLE;
        }
    }
}
pub unsafe fn gui(vtable: &Vtable) {
    (vtable.gui_register_menu_section)(Some(gui_callback as _), null_mut());
}
