use crate::print::debug_log;

use core::ffi::c_char;
use std::fs::File;
use std::io::BufRead;

fn open_file(file_name: *const c_char) -> Result<File, Box<dyn std::error::Error>> {
	let file_name_rust = unsafe { std::ffi::CStr::from_ptr(file_name).to_str()?};
	let file: File = std::fs::File::open(file_name_rust)?;
	return Ok(file);
}

#[unsafe(no_mangle)]
pub extern "C" fn parse_obj(file_name: *const c_char) {
	let file = match open_file(file_name) {
		Ok(s) => s,
		Err(e) => {
			debug_log(0, 0, &e.to_string());
			return ;
		}
	};
	let mut reader = std::io::BufReader::new(file);
	let mut line: String = String::from("");
	let mut r: usize = 1;
	while r != 0 {
		r =  match reader.read_line(&mut line) {
			Ok(s) => s,
			Err(e) => {
				debug_log(0, 0, &e.to_string());
				return ;
			}
		};
		line.clear();
	}
	debug_log(0, 0, &line.to_string());
}
