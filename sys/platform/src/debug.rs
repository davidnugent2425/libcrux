use std::ffi::CStr;
use libc::{c_char, c_void, sysctlbyname, uname, utsname};

fn main() {
    println!("=== Debugging macOS ARM Platform Detection ===\n");
    
    // Check if we're detected as ARM
    let mut buf = utsname {
        sysname: [c_char::default(); 256],
        nodename: [c_char::default(); 256],
        release: [c_char::default(); 256],
        version: [c_char::default(); 256],
        machine: [c_char::default(); 256],
    };
    
    let error = unsafe { uname(&mut buf) };
    if error != 0 {
        println!("❌ uname() failed with error: {}", error);
        return;
    }
    
    let machine_str = unsafe {
        CStr::from_ptr(buf.machine.as_ptr())
    };
    println!("Machine type: {:?}", machine_str);
    
    let arm = buf.machine[0] == 97 && buf.machine[1] == 114 && buf.machine[2] == 109;
    if !arm {
        println!("❌ Not detected as ARM - SIMD tests won't be relevant");
        return;
    }
    
    println!("✅ Detected as ARM machine\n");
    
    // Now test the sysctl calls
    println!("=== Testing sysctl calls ===");
    
    // Test different sysctl strings
    let test_strings = vec![
        ("hw.optional.AdvSIMD", "hw.optional.AdvSIMD\0"),
        ("hw.optional.neon", "hw.optional.neon\0"),  // Alternative
    ];
    
    for (name, cstr) in test_strings {
        let mut ret = 0i64;
        let mut size = std::mem::size_of::<i64>();
        let error = unsafe {
            sysctlbyname(
                cstr.as_ptr() as *const c_char,
                &mut ret as *mut _ as *mut c_void,
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        
        println!("{}: error={}, value={}, supported={}", 
                 name, error, ret, error == 0 && ret > 0);
    }
    
    println!("\n=== Testing with libcrux-platform ===");
    println!("simd128_support(): {}", libcrux_platform::simd128_support());
    println!("adv_simd_support(): {}", libcrux_platform::adv_simd_support());
}

