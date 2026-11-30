use crate::print::debug_log;

use core::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn parse_obj(file_name: *const c_char) {
	let file_name_rust = match unsafe { std::ffi::CStr::from_ptr(file_name).to_str() } {
		Ok(s) => s,
		Err(e) => {
			debug_log(0, 0, &e.to_string());
			return;
		},
	};
	let file = std::fs::File::open(file_name_rust);
	if file.is_err() {
		debug_log(0, 0, "Failed to open the selected file");
		return ;
	}
	// let mut contents = String::new();
	// file.read_to_string(&mut contents)?;
}
