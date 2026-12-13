pub mod parse_face;
pub mod error;

use crate::parse_obj::parse_face::{add_face_from_line, face_info};
use crate::parse_obj::error::ParsingError;
use crate::print::debug_log;

use core::ffi::c_char;
use std::fs::File;
use std::io::BufRead;

fn open_file(file_name: *const c_char) -> Result<File, Box<dyn std::error::Error>> {
	let file_name_rust = unsafe { std::ffi::CStr::from_ptr(file_name).to_str()?};
	let file: File = std::fs::File::open(file_name_rust)?;
	return Ok(file);
}

fn vec_to_array<T, const N: usize>(v: Vec<T>) -> Result<[T; N], Vec<T>> {
	v.try_into()
}

fn add_vertex_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, vec: &mut Vec<[f32; 4]>) -> Result<(), ParsingError> {
	let mut tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	let tmp_vec_len = tmp_vec.len();

	if tmp_vec_len != 3 && tmp_vec_len != 4 {
		return Err(ParsingError::InvalidVertexLen);
	}
	else if tmp_vec.len() == 3 {		// set w argument to 1
		tmp_vec.push(1.0);
	}
	match vec_to_array(tmp_vec) {
		Ok(s) => vec.push(s),
		Err(_e) => { debug_log(0, 11, "invalid vertex "); return Err(ParsingError::InvalidVertexLen); }
	};
	return Ok(());
}

fn add_normal_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, normal: &mut Vec<[f32; 3]>) -> Result<(), ParsingError> {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() != 3 {
		return Err(ParsingError::InvalidNormalLen);
	}
	let array = match vec_to_array(tmp_vec) {
		Ok(s) => s,
		Err(_e) => { return Err(ParsingError::InvalidNormalLen) }
	};
	normal.push(array);
	return Ok(());
}

fn add_texture_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, normal: &mut Vec<[f32; 2]>) -> Result<(), ParsingError> {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() != 2 {
		return Err(ParsingError::InvalidTextureLen);
	}
	let array = match vec_to_array(tmp_vec) {
		Ok(s) => s,
		Err(_e) => { return Err(ParsingError::InvalidTextureLen) }
	};
	normal.push(array);
	return Ok(());
}

fn parse_line(line: &mut String, vertex: &mut Vec<[f32; 4]>, normal: &mut Vec<[f32; 3]>, texture: &mut Vec<[f32; 2]>, face_table: &mut Vec<i64>, face_info: &mut Vec<face_info>) -> Result<(), ParsingError> {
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

#[unsafe(no_mangle)]
pub extern "C" fn parse_obj(file_name: *const c_char) {
	let mut vertex: Vec<[f32; 4]> = vec![];
	let mut normal: Vec<[f32; 3]> = vec![];
	let mut texture: Vec<[f32; 2]> = vec![];
	let mut face_table: Vec<i64> = vec![];			// all face in row
	let mut face_info: Vec<face_info> = vec![];	// get face by face and refer to face_table

	let file = match open_file(file_name) {
		Ok(s) => s,
		Err(e) => {
			debug_log(0, 0, &e.to_string());
			return ;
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
				return ;
			}
		};
		let r = parse_line(&mut line, &mut vertex, &mut normal, &mut texture, &mut face_table, &mut face_info);
		match r {
			Ok(_s) => {},
			Err(e) => {debug_log(0, 15, e.as_str()); return ;}
		} 
		line.clear();
	}
	debug_log(0, 0 + 1, &(vertex.len().to_string() + &" vertex len".to_owned()));
	debug_log(0, 1 + 1, &(normal.len().to_string() + &" normal len".to_owned()));
	debug_log(0, 2 + 1, &(texture.len().to_string() + &" texture len".to_owned()));
	debug_log(0, 3 + 1, &(face_table.len().to_string() + &" face len".to_owned()));
}
