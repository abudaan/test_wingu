// Version string for debugging, because deployment sometimes
// seems to fail quietly
const VERSION: u8 = 12;

/// Format log message
pub fn log(log_type: &str, message: String) {
    println!("[{:?}|v{:?}] {:?}", log_type, VERSION, message);
}
