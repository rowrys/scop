
pub enum ParsingError {
	// InvalidVertex,
	InvalidVertexLen,

	// InvalidTexture,
	InvalidTextureLen,

	// InvalidNormal,
	InvalidNormalLen,

	InvalidFace,
	InvalidFaceLayout,
	InvalidFaceLen,
}

impl ParsingError {
	pub fn as_str(&self) -> &'static str {
		match self {
			// ParsingError::InvalidVertex => "Hello",
			ParsingError::InvalidVertexLen => "Invalid vertex, 3 point is required and 4 max",

			// ParsingError::InvalidTexture => "Hello",
			ParsingError::InvalidTextureLen => "Invalid texture, 2 point is required",

			// ParsingError::InvalidNormal => "Hello",
			ParsingError::InvalidNormalLen => "Invalid normal, 3 point is required",

			ParsingError::InvalidFace => "Invalid face",
			ParsingError::InvalidFaceLayout => "Invalid face layout",
			ParsingError::InvalidFaceLen => "Invalid face, a minimun of 3 point is required",
		}
	}
}
