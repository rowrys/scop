use std::mem;

#[unsafe(no_mangle)]
pub extern "C" fn hello_rust() -> u8 {
	43
}

#[unsafe(no_mangle)]
pub extern  "C" fn get_vec(len: *mut usize, capacity: *mut usize, array: *mut*mut u8) {
	let mut vec: Vec<u8> = vec![1, 2, 3, 4];
	vec.push(5);
	unsafe {
		*len = vec.len();
		*capacity = vec.capacity();
		*array = vec.as_mut_ptr();
	}
	mem::forget(vec);
}

#[unsafe(no_mangle)]
pub extern  "C" fn destroy_vec(len: usize, capacity: usize, array: *mut u8) {
	unsafe {
		let _vec = Vec::from_raw_parts(array, len, capacity);
	}
}
