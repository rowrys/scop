
pub enum ParsingError {
	InvalidVertexLen,

	InvalidTextureLen,

	InvalidNormalLen,

	InvalidFaceLayout,
	InvalidFaceLen,
}

impl ParsingError {
	pub fn as_str(&self) -> &'static str {
		match self {
			ParsingError::InvalidVertexLen => "Invalid vertex, 3 point is required and 4 max",

			ParsingError::InvalidTextureLen => "Invalid texture, 2 point is required",

			ParsingError::InvalidNormalLen => "Invalid normal, 3 point is required",

			ParsingError::InvalidFaceLayout => "Invalid face layout",
			ParsingError::InvalidFaceLen => "Invalid face, a minimun of 3 point is required",
		}
	}
}
