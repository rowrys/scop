use crate::print::debug_log;

use core::ffi::c_char;
use std::fs::File;
use std::io::BufRead;
// use std::sync::{LazyLock, Mutex};

// static G_TEST: LazyLock<Mutex<Vec<u32>>> =  LazyLock::new(|| Mutex::new(vec![]));

#[derive(PartialEq)]
#[derive(Clone, Copy)]
enum EFaceLayout {
	Vertex,
	VertexTexture,
	VertexNormal,
	VertexTextureNormal,
	Unknown,
}

#[repr(C)]
struct face_info {
	idx: usize,			// start index of vertex in face_table
	flags_index: u8,	// 001 = x; 011 = x/x; 111 = x/x/x; 101 = x//x
}

fn open_file(file_name: *const c_char) -> Result<File, Box<dyn std::error::Error>> {
	let file_name_rust = unsafe { std::ffi::CStr::from_ptr(file_name).to_str()?};
	let file: File = std::fs::File::open(file_name_rust)?;
	return Ok(file);
}

fn vec_to_array<T, const N: usize>(v: Vec<T>) -> Result<[T; N], Vec<T>> {
	v.try_into()
}

fn add_vertex_from_line(splited_line: std::str::SplitWhitespace<'_>, vec: &mut Vec<[f32; 4]>) {
	let mut tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() == 3 {		// set w argument to 1
		tmp_vec.push(1.0);
	}
	match vec_to_array(tmp_vec) {
		Ok(s) => vec.push(s),
		Err(_e) => { debug_log(0, 11, "invalid vertex "); return; }
	};
}

fn add_to_array_from_line<const N: usize>(splited_line: std::str::SplitWhitespace<'_>, vec: &mut Vec<[f32; N]>) {
	let tmp_vec = splited_line.filter_map(|s| s.parse::<f32>().ok()).collect::<Vec<f32>>();
	if tmp_vec.len() == N {
		let array = match vec_to_array(tmp_vec) {
			Ok(s) => s,
			Err(_e) => { return; }
		};
		vec.push(array);
	}
}

fn get_face_layout(str: &str) -> EFaceLayout {
	let mut face_layout: u8 = 0;
	let mut found_digit: bool = false;

	for c in str.chars() {
		if c.is_numeric() {
			found_digit = true;
			face_layout |= 1;
		}
		else if c == '/' {
			face_layout <<= 1;
			found_digit = false;
		}
	}
	if !found_digit {
		return EFaceLayout::Unknown;	// the line do not end with digit
	}
	match face_layout {
		1 => EFaceLayout::Vertex,				// 001; nb of bits at 1: 1 = nb of push for each point of the vertex
		3 => EFaceLayout::VertexTexture,		// 011; nb of bits at 1: 2 = nb of push for each point of the vertex
		5 => EFaceLayout::VertexNormal,			// 101; nb of bits at 1: 2 = nb of push for each point of the vertex
		7 => EFaceLayout::VertexTextureNormal,	// 111; nb of bits at 1: 3 = nb of push for each point of the vertex
		_ => EFaceLayout::Unknown				// parsing error
	}
}

fn get_face_info(splited_line: std::str::SplitWhitespace<'_>) -> EFaceLayout {
	// let mut face_format;
	let mut ref_face_layout = EFaceLayout::Unknown;
	let mut face_layout = EFaceLayout::Unknown;

	for (i, str) in splited_line.enumerate() {
		// face_format = str.chars().filter(|c| *c == '/').count();
		face_layout = get_face_layout(str);
		if i == 0 {
			ref_face_layout = face_layout;
		}
		else if face_layout != ref_face_layout {
			debug_log(0, 9, "failded parse face invalid format");
			return EFaceLayout::Unknown;
		}
	}
	face_layout
}

fn push_vertex_face(tmp_face: &Vec<i64>, face_table: &mut Vec<i64>) {
	debug_log(0, 12, "vertex");
	if tmp_face.len() < 3 {
		debug_log(0, 10, &("failded to parse face line to short".to_owned() + &tmp_face.len().to_string()));
		return ;
	}
	for i in 0..tmp_face.len() - 2 {
		face_table.push(tmp_face[0]);
		face_table.push(tmp_face[1 + i]);
		face_table.push(tmp_face[2 + i]);
	}
}

fn push_vertex_texture_face(tmp_face: &Vec<i64>, face_table: &mut Vec<i64>) {
	debug_log(0, 12, "texture");
	if tmp_face.len() < 3 * 2 {
		debug_log(0, 10, &("failded to parse face line to short".to_owned() + &tmp_face.len().to_string()));
		return ;
	}
	for i in 0..(tmp_face.len() / 2) - 2 {
		face_table.push(tmp_face[0]);
		face_table.push(tmp_face[1]);

		face_table.push(tmp_face[2 + i]);
		face_table.push(tmp_face[3 + i]);

		face_table.push(tmp_face[4 + i]);
		face_table.push(tmp_face[5 + i]);
	}
}

#[inline(always)]
fn push_vertex_normal_face(tmp_face: &Vec<i64>, face_table: &mut Vec<i64>) {
	push_vertex_texture_face(tmp_face, face_table);
	debug_log(0, 12, "normal");
}

fn push_vertex_texture_normal_face(tmp_face: &Vec<i64>, face_table: &mut Vec<i64>) {
	debug_log(0, 12, "texture_normal");
	if tmp_face.len() < 3 * 3 {
		debug_log(0, 10, &("failded to parse face line to short".to_owned() + &tmp_face.len().to_string()));
		return ;
	}
	for i in 0..(tmp_face.len() / 3) - 2 {
		face_table.push(tmp_face[0]);
		face_table.push(tmp_face[1]);
		face_table.push(tmp_face[2]);

		face_table.push(tmp_face[3 + i]);
		face_table.push(tmp_face[4 + i]);
		face_table.push(tmp_face[5 + i]);

		face_table.push(tmp_face[6 + i]);
		face_table.push(tmp_face[7 + i]);
		face_table.push(tmp_face[8 + i]);
	}
}

fn add_face_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, face_table: &mut Vec<i64>) {
	let face_layout = get_face_info(splited_line.clone());
	let tmp_face = splited_line.flat_map(|word| word.split('/').filter_map(|s| s.parse::<i64>().ok())).collect::<Vec<i64>>();
	
	match face_layout {
		EFaceLayout::Vertex => {push_vertex_face(&tmp_face, face_table);},
		EFaceLayout::VertexTexture => {push_vertex_texture_face(&tmp_face, face_table);},
		EFaceLayout::VertexNormal => {push_vertex_normal_face(&tmp_face, face_table);},
		EFaceLayout::VertexTextureNormal => {push_vertex_texture_normal_face(&tmp_face, face_table);},
		EFaceLayout::Unknown => { debug_log(0, 10, "face layout error"); return ; }
	};
}

fn parse_line(line: &mut String, vertex: &mut Vec<[f32; 4]>, normal: &mut Vec<[f32; 3]>, texture: &mut Vec<[f32; 2]>, face_table: &mut Vec<i64>) {
	let mut splited_line: std::str::SplitWhitespace<'_> = line.split_whitespace();
	let line_type = splited_line.next();
	match line_type {
		Some("v") => {add_vertex_from_line(splited_line, vertex);},
		Some("vn") => {add_to_array_from_line(splited_line, normal);},
		Some("vt") => {add_to_array_from_line(splited_line, texture);},
		Some("f") => {add_face_from_line(&mut splited_line, face_table);},
		_ => {}
	}
}

#[unsafe(no_mangle)]
pub extern "C" fn parse_obj(file_name: *const c_char) {
	// TODO stop using vec of vec c especially for normal [f32: 3] and texture [f32: 2]
	let mut vertex: Vec<[f32; 4]> = vec![];
	let mut normal: Vec<[f32; 3]> = vec![];
	let mut texture: Vec<[f32; 2]> = vec![];
	let mut face_table: Vec<i64> = vec![];				// all face in row
	let mut face_info: Vec<face_info> = vec![];			// get face by face and refer to face_table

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
		parse_line(&mut line, &mut vertex, &mut normal, &mut texture, &mut face_table);
		line.clear();
	}
	debug_log(0, 0 + 1, &(vertex.len().to_string() + &" vertex len".to_owned()));
	debug_log(0, 1 + 1, &(normal.len().to_string() + &" normal len".to_owned()));
	debug_log(0, 2 + 1, &(texture.len().to_string() + &" texture len".to_owned()));
	debug_log(0, 3 + 1, &(face_table.len().to_string() + &" face len".to_owned()));
}
