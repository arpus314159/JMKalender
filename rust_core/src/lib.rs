pub mod core;

use jni::objects::{JClass, JString};
use jni::sys::jboolean;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_ws_xsoh_etar_RustCore_isValidRrule(
    mut env: JNIEnv,
    _class: JClass,
    rrule: JString,
) -> jboolean {
    let Ok(s) = env.get_string(&rrule) else {
        return 0;
    };
    if core::is_valid_rrule(&s.to_string_lossy()) { 1 } else { 0 }
}

#[no_mangle]
pub extern "system" fn Java_ws_xsoh_etar_RustCore_countIcsEvents(
    mut env: JNIEnv,
    _class: JClass,
    ics_text: JString,
) -> jni::sys::jint {
    let Ok(s) = env.get_string(&ics_text) else {
        return 0;
    };
    core::parse_ics_events(&s.to_string_lossy()).len() as jni::sys::jint
}
