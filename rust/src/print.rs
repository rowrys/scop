
unsafe extern "C" {
	fn rust_log(pos_x: u8, pos_y: u8, msg: *const u8);
}

pub fn debug_log(pos_x: u8, pos_y: u8, msg: &str) {
	if let Ok(c_str) = std::ffi::CString::new(msg) {
		unsafe { rust_log(pos_x, pos_y, c_str.as_ptr()); }
	}
}
