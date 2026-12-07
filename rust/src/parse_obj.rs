use crate::print::debug_log;

use core::ffi::c_char;
use std::fs::File;
use std::io::BufRead;
// use std::sync::{LazyLock, Mutex};

// static G_TEST: LazyLock<Mutex<Vec<u32>>> =  LazyLock::new(|| Mutex::new(vec![]));

fn open_file(file_name: *const c_char) -> Result<File, Box<dyn std::error::Error>> {
	let file_name_rust = unsafe { std::ffi::CStr::from_ptr(file_name).to_str()?};
	let file: File = std::fs::File::open(file_name_rust)?;
	return Ok(file);
}

fn vec_to_array<T, const N: usize>(v: Vec<T>) -> Result<[T; N], Vec<T>> {
	v.try_into()
}

fn add_to_array_from_line<const N: usize>(splited_line: std::str::SplitWhitespace<'_>, vec: &mut Vec<[f32; N]>) {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() == N {
		let array = match vec_to_array(tmp_vec) {
			Ok(s) => s,
			Err(_e) => { return; }
		};
		vec.push(array);
	} else {
		debug_log(0, 0, "Parssing error! on add_to_vec_from_line");
	}
}

fn add_vertex_from_line(splited_line: std::str::SplitWhitespace<'_>, vec: &mut Vec<Vec<f32>>) {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() == 3 || tmp_vec.len() == 6 {
		vec.push(tmp_vec);
	} else {
		debug_log(0, 0, "Parssing error! on add_to_vec_from_line");
	}
}

fn add_face_from_line(line: &String, splited_line: std::str::SplitWhitespace<'_>, face: &mut Vec<Vec<f32>>) {
	let tmp_face = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_face.len() >= 3 {
		face.push(tmp_face);
	} else {
		debug_log(0, 0, line);
	}
}

fn parse_line(line: &mut String, vertex: &mut Vec<Vec<f32>>, normal: &mut Vec<[f32; 3]>, texture: &mut Vec<[f32; 2]>, face: &mut Vec<Vec<f32>>) {
	let mut splited_line: std::str::SplitWhitespace<'_> = line.split_whitespace();
	let line_type = splited_line.next();
	match line_type {
		Some("v") => {add_vertex_from_line(splited_line, vertex);},
		Some("vn") => {add_to_array_from_line(splited_line, normal);},
		Some("vt") => {add_to_array_from_line(splited_line, texture);},
		Some("f") => {add_face_from_line(line, splited_line, face);},
		_ => {}
	}
}

#[unsafe(no_mangle)]
pub extern "C" fn parse_obj(file_name: *const c_char) {
	// TODO stop using vec of vec c especially for normal [f32: 3] and texture [f32: 2]
	let mut vertex: Vec<Vec<f32>> = vec![];
	let mut normal: Vec<[f32; 3]> = vec![];
	let mut texture: Vec<[f32; 2]> = vec![];
	let mut face: Vec<Vec<f32>> = vec![];
	let file = match open_file(file_name) {
		Ok(s) => s,
		Err(e) => {
			debug_log(0, 0, &e.to_string());
			return ;
		}
	};
	// G_TEST.lock().unwrap().push(42);
	let mut reader = std::io::BufReader::new(file);
	let mut line: String = String::new();
	let mut r: usize = 1;
	while r != 0 {
		r = match reader.read_line(&mut line) {
			Ok(s) => s,
			Err(e) => {
				debug_log(0, 0, &e.to_string());
				return ;
			}
		};
		parse_line(&mut line, &mut vertex, &mut normal, &mut texture, &mut face);
		line.clear();
	}
	debug_log(0, 0 + 1, &(vertex.len().to_string() + &"vertex len".to_owned()));
	debug_log(0, 1 + 1, &(normal.len().to_string() + &"normal len".to_owned()));
	debug_log(0, 2 + 1, &(texture.len().to_string() + &"texture len".to_owned()));
	debug_log(0, 3 + 1, &(face.len().to_string() + &"face len".to_owned()));
}
