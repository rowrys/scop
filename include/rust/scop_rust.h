#ifndef RUST_SCOP_H
# define RUST_SCOP_H

# include <stddef.h>
# include <stdint.h>
# include <stdbool.h>

// let mut vertex: Vec<f32> = vec![];
// let mut normal: Vec<f32> = vec![];
// let mut texture: Vec<f32> = vec![];
// let mut face_table: Vec<i64> = vec![];		// all face in row
// let mut face_info: Vec<face_info> = vec![];	// get face by face and refer to face_table

typedef struct s_face_info {
	size_t	idx;
	uint8_t	flags_index;
}	t_face_info;

typedef struct s_vec_obj {
	struct {
		float*	array;
		size_t	len;
		size_t	capacity;
	}	vertex;
	struct {
		float*	array;
		size_t	len;
		size_t	capacity;
	}	normal;
	struct {
		float*	array;
		size_t	len;
		size_t	capacity;
	}	texture;
	struct {
		struct {
			uint16_t*	array;
			size_t		len;
			size_t		capacity;
		} table;
		struct {
			t_face_info*	array;
			size_t			len;
			size_t			capacity;
		}	info;
	}	face;
	struct {
		float	x;
		float	y;
		float	z;
	}	average_obj;
}	t_vec_obj;

bool	parse_obj(char* file_name, t_vec_obj* vec_obj);
void	destroy_vec_obj(t_vec_obj* vec_obj);

#endif