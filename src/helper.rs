use std::ffi::{c_char, c_void};
use crate::plugin_api::Vtable;
use crate::VTABLE;

pub unsafe fn get_hachimi_and_interceptor() -> (*const c_void, *const c_void) {
    unsafe {
        let vtable = VTABLE.unwrap();
        let hachimi = (vtable.hachimi_instance)();
        let interceptor = (vtable.hachimi_get_interceptor)(hachimi);
        (hachimi, interceptor)
    }
}

fn get_method(
    image_name: &str,
    namespace_name:&str,
    class_name: &str,
    method_name: &str,
    num_args: i32,
)->*mut c_void {
    let class=crate::il2cpp::helper::get_class_from_image(image_name,format!("{}.{}",namespace_name,class_name).as_str());
    crate::il2cpp::helper::get_method(class,method_name,num_args)
}

pub unsafe  fn rehook(
    vtable: &Vtable,
    image: &str,
    namespace:&str,
    class: &str,
    method_name: &str,
    num_args: i32,
    hook_addr: *mut c_void
)->Result<(*mut c_void, *mut c_void),()> {
    let start=get_method(image,namespace,class,method_name,num_args);

    let offset = std::ptr::read_unaligned(start.add(1) as *const i32); // 读取 4 字节偏移

    let trampoline_addr = (start as i64).wrapping_add(5).wrapping_add(offset as i64) as *mut u8;


    let mut old_hook_addr: usize = trampoline_addr as usize;

    if *trampoline_addr == 0xFF && *trampoline_addr.add(1) == 0x25 {
        let real_fn_ptr = std::ptr::read_unaligned(trampoline_addr.add(6) as *const usize);
        old_hook_addr = real_fn_ptr;
    } else {
        return Err(());
    }
    let (_,interceptor) = get_hachimi_and_interceptor();
    let  addr=(vtable.interceptor_unhook)(interceptor,old_hook_addr as *mut c_void);
    let orig = (vtable.interceptor_hook)(
        interceptor,
        addr as _,
        old_hook_addr as _,
    );


    let mut start:*mut c_void = get_method(image,namespace,class,method_name,num_args);
    let (_, interceptor) = get_hachimi_and_interceptor();
    let offset = std::ptr::read_unaligned(start.add(1) as *const i32); // 读取 4 字节偏移

    let trampoline_addr = (start as i64).wrapping_add(5).wrapping_add(offset as i64) as *mut u8;

    let old_hook=(vtable.interceptor_hook)(
        interceptor,
        trampoline_addr as *mut c_void,
        hook_addr,
    );
    Ok((orig,old_hook))
}