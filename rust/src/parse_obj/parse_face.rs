use crate::print::debug_log;
use crate::parse_obj::error::ParsingError;

#[repr(u8)]
#[derive(PartialEq, Clone, Copy)]
enum EFaceLayout {
	Vertex,
	VertexTexture,
	VertexNormal,
	VertexTextureNormal,
	Unknown,
}

#[repr(C)]
pub struct FaceInfo {
	idx: usize,
	flags_index: EFaceLayout,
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
	let mut ref_face_layout = EFaceLayout::Unknown;
	let mut face_layout = EFaceLayout::Unknown;

	for (i, str) in splited_line.enumerate() {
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

fn push_vertex_face(tmp_face: &Vec<u16>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>) -> Result<(), ParsingError> {
	debug_log(0, 12, "vertex");
	if tmp_face.len() < 3 {
		debug_log(0, 10, &("failded to parse face line to short".to_owned() + &tmp_face.len().to_string()));
		return Err(ParsingError::InvalidFaceLen);
	}
	for i in 0..tmp_face.len() - 2 {
		face_info.push(FaceInfo { idx: (face_table.len()), flags_index: (EFaceLayout::Vertex) });

		face_table.push(tmp_face[0]);
		face_table.push(tmp_face[1 + i]);
		face_table.push(tmp_face[2 + i]);
	}
	return Ok(());
}

fn push_vertex_texture_face(tmp_face: &Vec<u16>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>, layout: EFaceLayout) -> Result<(), ParsingError> {
	debug_log(0, 12, "texture");
	if tmp_face.len() < 3 * 2 {
		debug_log(0, 10, &("failded to parse face line to short".to_owned() + &tmp_face.len().to_string()));
		return Err(ParsingError::InvalidFaceLen);
	}
	for i in 0..(tmp_face.len() / 2) - 2 {
		face_info.push(FaceInfo { idx: (face_table.len()), flags_index: (layout) });

		face_table.push(tmp_face[0]);
		face_table.push(tmp_face[1]);

		face_table.push(tmp_face[2 + i]);
		face_table.push(tmp_face[3 + i]);

		face_table.push(tmp_face[4 + i]);
		face_table.push(tmp_face[5 + i]);
	}
	return Ok(());
}

#[inline(always)]
fn push_vertex_normal_face(tmp_face: &Vec<u16>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>, layout: EFaceLayout) -> Result<(), ParsingError> {
	push_vertex_texture_face(tmp_face, face_table, face_info, layout)?;
	debug_log(0, 12, "normal");
	return Ok(());
}

fn push_vertex_texture_normal_face(tmp_face: &Vec<u16>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>) -> Result<(), ParsingError> {
	debug_log(0, 12, "texture_normal");
	if tmp_face.len() < 3 * 3 {
		debug_log(0, 10, &("failded to parse face line to short".to_owned() + &tmp_face.len().to_string()));
		return Err(ParsingError::InvalidFaceLen);
	}
	for i in 0..(tmp_face.len() / 3) - 2 {
		face_info.push(FaceInfo { idx: (face_table.len()), flags_index: (EFaceLayout::VertexTextureNormal) });
	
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
	return Ok(());
}

pub fn add_face_from_line(splited_line: &mut std::str::SplitWhitespace<'_>, face_table: &mut Vec<u16>, face_info: &mut Vec<FaceInfo>) -> Result<(), ParsingError> {
	let face_layout = get_face_info(splited_line.clone());
	let tmp_face = splited_line.flat_map(|word| word.split('/').filter_map(|s| s.parse::<u16>().ok())).collect::<Vec<u16>>();

	match face_layout {
		EFaceLayout::Vertex => {push_vertex_face(&tmp_face, face_table, face_info)?;},
		EFaceLayout::VertexTexture => {push_vertex_texture_face(&tmp_face, face_table, face_info, EFaceLayout::VertexTexture)?;},
		EFaceLayout::VertexNormal => {push_vertex_normal_face(&tmp_face, face_table, face_info, EFaceLayout::VertexNormal)?;},
		EFaceLayout::VertexTextureNormal => {push_vertex_texture_normal_face(&tmp_face, face_table, face_info)?;},
		EFaceLayout::Unknown => { debug_log(0, 10, "face layout error"); return Err(ParsingError::InvalidFaceLayout); }
	};
	return Ok(());
}
