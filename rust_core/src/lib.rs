pub mod core;

use jni::objects::{JClass, JObject, JString};
use jni::sys::{jboolean, jint, jobjectArray};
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
) -> jint {
    let Ok(s) = env.get_string(&ics_text) else {
        return 0;
    };
    core::parse_ics_events(&s.to_string_lossy()).len() as jint
}

#[no_mangle]
pub extern "system" fn Java_ws_xsoh_etar_RustCore_expandRrule(
    mut env: JNIEnv,
    _class: JClass,
    dtstart: JString,
    rrule: JString,
    max_occurrences: jint,
) -> jobjectArray {
    let empty = |env: &mut JNIEnv| -> jobjectArray {
        env.new_object_array(0, "java/lang/String", JObject::null())
            .map(|arr| arr.into_raw())
            .unwrap_or_else(|_| std::ptr::null_mut())
    };

    let Ok(dt_str) = env.get_string(&dtstart) else {
        return empty(&mut env);
    };
    let Ok(rr_str) = env.get_string(&rrule) else {
        return empty(&mut env);
    };
    let limit = max_occurrences.max(0) as usize;
    let dates = core::expand_rrule_dates(&dt_str.to_string_lossy(), &rr_str.to_string_lossy(), limit);

    let Ok(arr) = env.new_object_array(
        dates.len() as i32,
        "java/lang/String",
        JObject::null(),
    ) else {
        return empty(&mut env);
    };

    for (i, d) in dates.iter().enumerate() {
        if let Ok(jstr) = env.new_string(d) {
            let _ = env.set_object_array_element(&arr, i as i32, jstr);
        }
    }
    arr.into_raw()
}
