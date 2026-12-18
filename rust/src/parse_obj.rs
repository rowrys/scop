pub mod parse_face;
pub mod error;

use crate::parse_obj::parse_face::{add_face_from_line, FaceInfo};
use crate::parse_obj::error::ParsingError;
use crate::print::debug_log;

use core::ffi::c_char;
use std::fs::File;
use std::io::BufRead;
use std::vec;

#[repr(C)]
pub struct Average_vertex_obj {
	pub average_x: f32,
	pub average_y: f32,
	pub average_z: f32,
}

#[repr(C)]
pub struct VecF32 {
	pub array: *mut f32,
	pub len: usize,
	pub capacity: usize,
}

#[repr(C)]
pub struct VecU16 {
	pub array: *mut u16,
	pub len: usize,
	pub capacity: usize,
}

#[repr(C)]
pub struct VecFaceInfo {
	pub array: *mut FaceInfo,
	pub len: usize,
	pub capacity: usize,
}

#[repr(C)]
pub struct FaceParse {
	pub table: VecU16,
	pub info: VecFaceInfo,
}

#[repr(C)]
pub struct VecObj {
	pub vertex: VecF32,
	pub normal: VecF32,
	pub texture: VecF32,
	pub face: FaceParse,
	pub average: Average_vertex_obj,
}

fn open_file(file_name: *const c_char) -> Result<File, Box<dyn std::error::Error>> {
	let file_name_rust = unsafe { std::ffi::CStr::from_ptr(file_name).to_str()?};
	let file: File = std::fs::File::open(file_name_rust)?;
	return Ok(file);
}

fn add_vertex_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, vec: &mut Vec<f32>) -> Result<(), ParsingError> {
	let mut tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	let tmp_vec_len = tmp_vec.len();

	if tmp_vec.len() == 3 {		// set w argument to 1
		tmp_vec.push(1.0);
	}
	else if tmp_vec_len != 4 {
		return Err(ParsingError::InvalidVertexLen);
	}
	vec.extend(tmp_vec);
	return Ok(());
}

fn add_normal_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, normal: &mut Vec<f32>) -> Result<(), ParsingError> {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() != 3 {
		return Err(ParsingError::InvalidNormalLen);
	}
	normal.extend(tmp_vec);
	return Ok(());
}

fn add_texture_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, normal: &mut Vec<f32>) -> Result<(), ParsingError> {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() != 2 {
		return Err(ParsingError::InvalidTextureLen);
	}
	normal.extend(tmp_vec);
	return Ok(());
}

fn parse_line(line: &mut String, vertex: &mut Vec<f32>, normal: &mut Vec<f32>, texture: &mut Vec<f32>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>) -> Result<(), ParsingError> {
	let mut splited_line: std::str::SplitWhitespace<'_> = line.split_whitespace();
	let line_type = splited_line.next();

	match line_type {
		Some("v") => {add_vertex_from_line(&mut splited_line, vertex)?;},
		Some("vn") => {add_normal_from_line(&mut splited_line, normal)?;},
		Some("vt") => {add_texture_from_line(&mut splited_line, texture)?;},
		Some("f") => {add_face_from_line(&mut splited_line, face_table, face_info)?;},
		_ => {}		// a comment
	}
	return Ok(());
}

fn get_obj_center(vertex: &mut Vec<f32>) -> Average_vertex_obj {
	let mut sum_x: f32 = 0.0;
	let mut sum_y: f32 = 0.0;
	let mut sum_z: f32 = 0.0;

	for i in (0..vertex.len()).step_by(4) {
		// this should not panic cause we have fill this vector by 4 at each time (trust)
		sum_x += vertex.get(i).unwrap().clone();
		sum_y += vertex.get(i + 1).unwrap().clone();
		sum_z += vertex.get(i + 2).unwrap().clone();
	}
	let nb_vertex = vertex.len() / 4;
	Average_vertex_obj {
		average_x: sum_x / nb_vertex as f32,
		average_y: sum_y / nb_vertex as f32,
		average_z: sum_z / nb_vertex as f32,
	}
}

fn fill_vec_obj(vec_obj: *mut VecObj, vertex: &mut Vec<f32>, normal: &mut Vec<f32>, texture: &mut Vec<f32>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>) {
	let average_vec = get_obj_center(vertex);
	unsafe {
		(*vec_obj).vertex.len = vertex.len();
		(*vec_obj).vertex.capacity = vertex.capacity();
		(*vec_obj).vertex.array = vertex.as_mut_ptr();

		(*vec_obj).normal.len = normal.len();
		(*vec_obj).normal.capacity = normal.capacity();
		(*vec_obj).normal.array = normal.as_mut_ptr();

		(*vec_obj).texture.len = texture.len();
		(*vec_obj).texture.capacity = texture.capacity();
		(*vec_obj).texture.array = texture.as_mut_ptr();

		(*vec_obj).face.table.len = face_table.len();
		(*vec_obj).face.table.capacity = face_table.capacity();
		(*vec_obj).face.table.array = face_table.as_mut_ptr();

		(*vec_obj).face.info.len = face_info.len();
		(*vec_obj).face.info.capacity = face_info.capacity();
		(*vec_obj).face.info.array = face_info.as_mut_ptr();

		(*vec_obj).average.average_x = average_vec.average_x;
		(*vec_obj).average.average_y = average_vec.average_y;
		(*vec_obj).average.average_z = average_vec.average_z;
	}
}

#[unsafe(no_mangle)]
pub extern "C" fn destroy_vec_obj(vec_obj: *mut VecObj) {
	unsafe {
		let _vertex = Vec::from_raw_parts((*vec_obj).vertex.array, (*vec_obj).vertex.len, (*vec_obj).vertex.capacity);
		let _normal = Vec::from_raw_parts((*vec_obj).normal.array, (*vec_obj).normal.len, (*vec_obj).normal.capacity);
		let _texture = Vec::from_raw_parts((*vec_obj).texture.array, (*vec_obj).texture.len, (*vec_obj).texture.capacity);
		let _face_table = Vec::from_raw_parts((*vec_obj).face.table.array, (*vec_obj).face.table.len, (*vec_obj).face.table.capacity);
		let _face_info = Vec::from_raw_parts((*vec_obj).face.info.array, (*vec_obj).face.info.len, (*vec_obj).face.info.capacity);
	}
}

#[unsafe(no_mangle)]
pub extern "C" fn parse_obj(file_name: *const c_char, vec_obj: *mut VecObj) -> bool {
	let mut vertex: Vec<f32> = vec![];			// store [f32; 4] in row
	let mut normal: Vec<f32> = vec![];			// sotre [f32; 3] in row
	let mut texture: Vec<f32> = vec![];			// sotre [f32; 2] in row
	let mut face_table: Vec<u16> = vec![];		// all face in row
	let mut face_info: Vec<FaceInfo> = vec![];	// get face by face and refer to face_table

	let file = match open_file(file_name) {
		Ok(s) => s,
		Err(e) => {
			debug_log(0, 0, &e.to_string());
			return true;
		}
	};
	let mut reader = std::io::BufReader::new(file);
	let mut line: String = String::new();
	let mut r: usize = 1;
	while r != 0 {
		r = match reader.read_line(&mut line) {
			Ok(s) => s,
			Err(e) => {
				debug_log(0, 0, &e.to_string());
				return true;
			}
		};
		let r = parse_line(&mut line, &mut vertex, &mut normal, &mut texture, &mut face_table, &mut face_info);
		match r {
			Ok(_s) => {},
			Err(e) => {debug_log(0, 15, e.as_str()); return true;}
		} 
		line.clear();
	}
	debug_log(0, 0 + 1, &(vertex.len().to_string() + &" vertex len".to_owned()));
	debug_log(0, 1 + 1, &(normal.len().to_string() + &" normal len".to_owned()));
	debug_log(0, 2 + 1, &(texture.len().to_string() + &" texture len".to_owned()));
	debug_log(0, 3 + 1, &(face_table.len().to_string() + &" face len".to_owned()));
	fill_vec_obj(vec_obj,  &mut vertex, &mut normal, &mut texture, &mut face_table, &mut face_info);
	std::mem::forget(vertex);
	std::mem::forget(normal);
	std::mem::forget(texture);
	std::mem::forget(face_table);
	std::mem::forget(face_info);
	return false;
}
